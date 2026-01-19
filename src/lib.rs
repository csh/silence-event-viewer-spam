use core::ffi::c_void;
use retour::static_detour;
use std::error::Error;
use windows::{
    Win32::Foundation::{HANDLE, HINSTANCE},
    Win32::Security::PSID,
    Win32::System::EventLog::REPORT_EVENT_TYPE,
    Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress},
    Win32::System::SystemServices::DLL_PROCESS_ATTACH,
    core::{BOOL, PCWSTR, s, w},
};

static_detour! {
    static ReportEventW_Detour: extern "system" fn(
        HANDLE,
        REPORT_EVENT_TYPE,
        u16,
        u32,
        PSID,
        u16,
        u32,
        *const PCWSTR,
        *const c_void
    ) -> BOOL;
}

fn report_event_w_hook(
    _h_event_log: HANDLE,
    _w_type: REPORT_EVENT_TYPE,
    _w_category: u16,
    _dw_event_id: u32,
    _lp_user_sid: PSID,
    _w_num_strings: u16,
    _dw_data_size: u32,
    _lp_strings: *const PCWSTR,
    _lp_raw_data: *const c_void,
) -> BOOL {
    BOOL::from(true)
}

#[unsafe(no_mangle)]
pub extern "system" fn DllMain(_: HINSTANCE, reason: u32, _: *const c_void) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        println!("[+] silence-event-viewer-spam: Initializing ReportEventW hook");

        std::thread::spawn(|| unsafe {
            match install_hook() {
                Ok(_) => println!("[+] silence-event-viewer-spam: EventLog hooks active."),
                Err(e) => eprintln!("[-] silence-event-viewer-spam: Hook error: {e}"),
            }
        });
    }
    BOOL::from(true)
}

unsafe fn install_hook() -> Result<(), Box<dyn Error>> {
    unsafe {
        let library = GetModuleHandleW(w!("advapi32.dll"))?;
        let address =
            GetProcAddress(library, s!("ReportEventW")).ok_or("Failed to find ReportEventW")?;

        let target: extern "system" fn(
            HANDLE,
            REPORT_EVENT_TYPE,
            u16,
            u32,
            PSID,
            u16,
            u32,
            *const PCWSTR,
            *const c_void,
        ) -> BOOL = core::mem::transmute(address);

        ReportEventW_Detour
            .initialize(target, report_event_w_hook)?
            .enable()?;

        Ok(())
    }
}
