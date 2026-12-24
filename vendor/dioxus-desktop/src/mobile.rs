/// Expose the `Java_dev_dioxus_main_Rust_*` functions to the JNI layer: since 0.55 wry's Kotlin declares them on a
/// `Rust` object, not on `WryActivity`.
/// We hardcode these to have a single trampoline for host Java code to call into.
///
/// This saves us from having to plumb the top-level package name all the way down into
/// this file. This is better for modularity (ie just call dioxus' main to run the app) as
/// well as cache thrashing since this crate doesn't rely on external env vars.
///
/// The CLI is expecting to find `dev.dioxus.main` in the final library. If you find a need to
/// change this, you'll need to change the CLI as well.
#[cfg(target_os = "android")]
#[no_mangle]
#[inline(never)]
pub extern "C" fn start_app() {
    use crate::Config;
    use dioxus_core::{Element, VirtualDom};
    use std::any::Any;

    // tao 0.38 gives `ndk_context` the application's context. Code written for Dioxus 0.7 (manganis'
    // `with_activity`, the app's own) expects the activity there, so it is put back at every `onCreate`.
    unsafe fn android_setup(
        package: &str,
        env: ::wry::prelude::JNIEnv<'_>,
        looper: &::ndk::looper::ThreadLooper,
        activity: ::wry::prelude::GlobalRef,
    ) {
        static ACTIVITY: std::sync::Mutex<Option<::wry::prelude::GlobalRef>> =
            std::sync::Mutex::new(None);

        let vm = env.get_java_vm().expect("the thread is attached to the VM");
        // Replaced only once `ndk_context` has the new one, so it never holds a freed reference
        let mut held = ACTIVITY.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            ::ndk_context::release_android_context();
            ::ndk_context::initialize_android_context(
                vm.get_java_vm_pointer() as *mut _,
                activity.as_obj().as_raw() as *mut _,
            );
        }
        *held = Some(activity.clone());
        drop(held);

        unsafe { wry::android_setup(package, env, looper, activity) }
    }

    tao::android_binding!(dev_dioxus, main, Rust, android_setup, root, tao);
    wry::android_binding!(dev_dioxus, main, wry);

    #[cfg(target_os = "android")]
    fn root() {
        fn stop_unwind<F: FnOnce() -> T, T>(f: F) -> T {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                Ok(t) => t,
                Err(err) => {
                    eprintln!("attempt to unwind out of `rust` with err: {:?}", err);
                    std::process::abort()
                }
            }
        }

        stop_unwind(|| unsafe {
            let mut main_fn_ptr = libc::dlsym(libc::RTLD_DEFAULT, b"main\0".as_ptr() as _);

            if main_fn_ptr.is_null() {
                main_fn_ptr = libc::dlsym(libc::RTLD_DEFAULT, b"_main\0".as_ptr() as _);
            }

            if main_fn_ptr.is_null() {
                panic!("Failed to find main symbol");
            }

            // Set the env vars that rust code might expect, passed off to us by the android app
            // Doing this before main emulates the behavior of a regular executable
            if cfg!(target_os = "android") && cfg!(debug_assertions) {
                // Load the env file from the session cache if we're in debug mode and on android
                //
                // This is a slightly hacky way of being able to use std::env::var code in android apps without
                // going through their custom java-based system.
                let env_file = dioxus_cli_config::android_session_cache_dir().join(".env");
                if let Ok(env_file) = std::fs::read_to_string(&env_file) {
                    for line in env_file.lines() {
                        if let Some((key, value)) = line.trim().split_once('=') {
                            std::env::set_var(key, value);
                        }
                    }
                }
            }

            let main_fn: extern "C" fn() = std::mem::transmute(main_fn_ptr);
            main_fn();
        });
    }
}
