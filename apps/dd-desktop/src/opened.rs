//! Files the system asks the app to open: on macOS a `.kibble` double-clicked in the
//! Finder (or dropped on the Dock icon) arrives as an "open documents" Apple event, not
//! as an argument; on Windows (and Linux) the file is the first argument.

use std::path::PathBuf;
use std::sync::Mutex;

/// Paths asked for and not yet opened.
static WAITING: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Start listening, before the event loop runs, so the file a launch was for isn't
/// missed; and take any file given as an argument.
pub fn listen() {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).filter(|p| p.is_file()).collect();
    WAITING.lock().unwrap_or_else(|e| e.into_inner()).extend(args);
    #[cfg(target_os = "macos")]
    mac::listen();
    #[cfg(windows)]
    register_file_types();
}

/// The files asked for since the last call.
pub fn take() -> Vec<PathBuf> {
    std::mem::take(&mut *WAITING.lock().unwrap_or_else(|e| e.into_inner()))
}

#[cfg(target_os = "macos")]
mod mac {
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, NSObject};
    use objc2::{AllocAnyThread, define_class, msg_send, sel};
    use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventManager, NSNotification, NSNotificationCenter, NSString, NSURL};

    /// 'aevt', 'odoc' and '----' (the event's files).
    const CORE_EVENT: u32 = u32::from_be_bytes(*b"aevt");
    const OPEN_DOCUMENTS: u32 = u32::from_be_bytes(*b"odoc");
    const DIRECT_OBJECT: u32 = u32::from_be_bytes(*b"----");

    define_class!(
        #[unsafe(super(NSObject))]
        #[name = "KibbleOpenDocuments"]
        struct Handler;

        impl Handler {
            #[unsafe(method(willFinishLaunching:))]
            fn will_finish_launching(&self, _note: &NSNotification) {
                handle_open_documents(self);
            }

            #[unsafe(method(openDocuments:withReply:))]
            fn open_documents(&self, event: &NSAppleEventDescriptor, _reply: &NSAppleEventDescriptor) {
                let list: Option<Retained<NSAppleEventDescriptor>> = unsafe { msg_send![event, paramDescriptorForKeyword: DIRECT_OBJECT] };
                let Some(list) = list else { return };
                let mut paths = Vec::new();
                for i in 1..=list.numberOfItems() {
                    let url: Option<Retained<NSURL>> = list.descriptorAtIndex(i).and_then(|d| d.fileURLValue());
                    if let Some(path) = url.and_then(|u| u.path()) {
                        paths.push(std::path::PathBuf::from(path.to_string()));
                    }
                }
                super::WAITING.lock().unwrap_or_else(|e| e.into_inner()).extend(paths);
            }
        }
    );

    /// AppKit puts its own handler for the event in place as the app launches, so ours
    /// goes in just after, as the app is about to finish launching (the moment Apple
    /// gives for it): in time for the file a launch was for, which arrives before the
    /// launch is done.
    pub fn listen() {
        let handler: Retained<Handler> = unsafe { msg_send![Handler::alloc(), init] };
        let center = NSNotificationCenter::defaultCenter();
        let name = NSString::from_str("NSApplicationWillFinishLaunchingNotification");
        unsafe {
            center.addObserver_selector_name_object(&handler, sel!(willFinishLaunching:), Some(&name), None);
        }
        // the centre and the event manager don't keep their observers: this one lives as
        // long as the app
        std::mem::forget(handler);
    }

    fn handle_open_documents(handler: &Handler) {
        let manager = NSAppleEventManager::sharedAppleEventManager();
        let target: &AnyObject = handler;
        unsafe {
            let _: () = msg_send![
                &manager,
                setEventHandler: target,
                andSelector: sel!(openDocuments:withReply:),
                forEventClass: CORE_EVENT,
                andEventID: OPEN_DOCUMENTS
            ];
        }
    }
}

/// On Windows, with no installer, the app registers the .kibble (and old .ddream) file
/// type for the user each time it starts somewhere new: Explorer shows the document
/// icon built into the .exe and opens the file in the app with a double-click. Only
/// the user's own settings are touched (HKEY_CURRENT_USER), so no administrator is
/// needed; a quiet background thread, so the window isn't kept waiting.
#[cfg(windows)]
pub fn register_file_types() {
    std::thread::spawn(|| {
        use std::os::windows::process::CommandExt;
        const NO_WINDOW: u32 = 0x0800_0000;
        let Ok(exe) = std::env::current_exe() else { return };
        let exe = exe.display().to_string();
        let command = format!("\"{exe}\" \"%1\"");
        let reg = |args: &[&str]| std::process::Command::new("reg").args(args).creation_flags(NO_WINDOW).output();
        const CLASS: &str = r"HKCU\Software\Classes\Kibble481.Project";
        // already pointing here: nothing to do
        if reg(&["query", &format!(r"{CLASS}\shell\open\command"), "/ve"])
            .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains(&command))
        {
            return;
        }
        let set = |key: &str, value: &str| reg(&["add", key, "/ve", "/d", value, "/f"]);
        let _ = set(CLASS, "Kibble-481 Project");
        let _ = set(&format!(r"{CLASS}\DefaultIcon"), &format!("\"{exe}\",-2"));
        let _ = set(&format!(r"{CLASS}\shell\open\command"), &command);
        for ext in [".kibble", ".ddream"] {
            let _ = set(&format!(r"HKCU\Software\Classes\{ext}"), "Kibble481.Project");
        }
        // tell Explorer, so the icons change without signing out
        #[link(name = "shell32")]
        unsafe extern "system" {
            fn SHChangeNotify(event: i32, flags: u32, item1: *const std::ffi::c_void, item2: *const std::ffi::c_void);
        }
        const ASSOCIATIONS_CHANGED: i32 = 0x0800_0000;
        unsafe { SHChangeNotify(ASSOCIATIONS_CHANGED, 0, std::ptr::null(), std::ptr::null()) };
    });
}
