use std::{
    ffi::OsStr,
    os::windows::ffi::OsStrExt,
    ptr,
    sync::
        atomic::{AtomicBool, AtomicUsize, Ordering},
    thread,
    time::Duration,
};

use windows_sys::Win32::{
    Foundation::BOOL,
    System::Services::{
        RegisterServiceCtrlHandlerExW, SERVICE_ACCEPT_SHUTDOWN, SERVICE_ACCEPT_STOP,
        SERVICE_CONTROL_SHUTDOWN, SERVICE_CONTROL_STOP, SERVICE_RUNNING, SERVICE_START_PENDING,
        SERVICE_STATUS, SERVICE_STATUS_HANDLE, SERVICE_STOPPED, SERVICE_STOP_PENDING,
        SERVICE_WIN32_OWN_PROCESS, SERVICE_TABLE_ENTRYW, SetServiceStatus,
        StartServiceCtrlDispatcherW,
    },
};

static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);
static SERVICE_HANDLE: AtomicUsize = AtomicUsize::new(0);

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|argument| argument == "--demo") {
        run_console_demo();
        return;
    }

    let service_name = "win32_service_demo";
    let service_name_wide = to_wide(service_name);

    let service_table = [
        SERVICE_TABLE_ENTRYW {
            lpServiceName: service_name_wide.as_ptr() as *mut u16,
            lpServiceProc: Some(service_main),
        },
        SERVICE_TABLE_ENTRYW {
            lpServiceName: ptr::null_mut(),
            lpServiceProc: None,
        },
    ];

    let started = unsafe { StartServiceCtrlDispatcherW(service_table.as_ptr()) };
    if started == 0 {
        println!("Service Control Manager did not start the service; running in console mode.");
        run_console_demo();
    }
}

unsafe extern "system" fn service_main(_argc: u32, _argv: *mut *mut u16) {
    println!("Service main entry point reached.");

    let service_name = "win32_service_demo";
    let service_name_wide = to_wide(service_name);
    let handler = unsafe {
        RegisterServiceCtrlHandlerExW(service_name_wide.as_ptr() as *mut u16, Some(service_ctrl_handler), ptr::null_mut())
    };

    if handler.is_null() {
        println!("RegisterServiceCtrlHandlerExW failed.");
        return;
    }

    SERVICE_HANDLE.store(handler as usize, Ordering::SeqCst);
    STOP_REQUESTED.store(false, Ordering::SeqCst);

    set_service_status(SERVICE_START_PENDING, 1, 1000);
    thread::sleep(Duration::from_secs(1));
    set_service_status(SERVICE_RUNNING, 0, 0);

    for _ in 0..10 {
        if STOP_REQUESTED.load(Ordering::SeqCst) {
            break;
        }
        println!("Service is running...");
        thread::sleep(Duration::from_secs(1));
    }

    if STOP_REQUESTED.load(Ordering::SeqCst) {
        set_service_status(SERVICE_STOP_PENDING, 1, 1000);
        thread::sleep(Duration::from_secs(1));
    }

    set_service_status(SERVICE_STOPPED, 0, 0);
    println!("Service stopped.");
}

unsafe extern "system" fn service_ctrl_handler(
    control: u32,
    _event_type: u32,
    _event_data: *mut std::ffi::c_void,
    _context: *mut std::ffi::c_void,
) -> u32 {
    match control {
        SERVICE_CONTROL_STOP | SERVICE_CONTROL_SHUTDOWN => {
            STOP_REQUESTED.store(true, Ordering::SeqCst);
            set_service_status(SERVICE_STOP_PENDING, 1, 1000);
            0
        }
        _ => 0,
    }
}

unsafe fn set_service_status(current_state: u32, check_point: u32, wait_hint: u32) {
    let mut status = SERVICE_STATUS {
        dwServiceType: SERVICE_WIN32_OWN_PROCESS,
        dwCurrentState: current_state,
        dwControlsAccepted: SERVICE_ACCEPT_STOP | SERVICE_ACCEPT_SHUTDOWN,
        dwWin32ExitCode: 0,
        dwServiceSpecificExitCode: 0,
        dwCheckPoint: check_point,
        dwWaitHint: wait_hint,
    };

    let handle = SERVICE_HANDLE.load(Ordering::SeqCst) as SERVICE_STATUS_HANDLE;
    let _ = SetServiceStatus(handle, &mut status);
}

fn run_console_demo() {
    println!("Win32 service demo.");
    println!("This example shows the service lifecycle callbacks used by the Service Control Manager.");
    println!("Run it on Windows as a real service, or use '--demo' to see the console-mode behavior.");
}

fn to_wide(value: &str) -> Vec<u16> {
    OsStr::new(value).encode_wide().chain(std::iter::once(0)).collect()
}
