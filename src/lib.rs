#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

extern crate openssl_sys as _;
extern crate libz_sys as _;
extern crate zstd_sys as _;
extern crate brotli_sys as _;

use std::ffi::CString;

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

pub fn run_hts_cli(args: &Vec<CString>) {
    // Keep the program name and all caller-provided strings alive for the
    // duration of the FFI call. Dropping a CString before hts_main runs
    // leaves dangling pointers in argv.
    let arg0 = CString::new("httrack").unwrap();
    let mut argv: Vec<*mut i8> = Vec::with_capacity(args.len() + 2);
    argv.push(arg0.as_ptr().cast_mut());
    for arg in args {
        argv.push(arg.as_c_str().as_ptr().cast_mut());
    }
    argv.push(std::ptr::null_mut());

    unsafe {
        hts_init();
        hts_main((argv.len() - 1) as i32, argv.as_mut_ptr());
    }

    // arg0 and argv are dropped here, after hts_main has returned.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn libhttrack_version_exists() {
        unsafe {
            // Initialize the engine once for this process.
            assert_eq!(hts_init(), 1);

            // The version string should be a non-null static pointer.
            let version = hts_version();
            assert!(!version.is_null());

            // Verify it looks like UTF-8 text.
            let cstr = std::ffi::CStr::from_ptr(version);
            let text = cstr.to_str().expect("hts_version() is not valid UTF-8");
            assert!(!text.is_empty());
        }
    }

    #[test]
    fn libhttrack_runs_cli() {
        run_hts_cli(&vec![CString::new("-#h").unwrap()]);
    }

    #[test]
    fn libhttrack_clones_example() {
        let tmp_dir = std::env::temp_dir().join("libhttrack_clones_example/");
        std::fs::create_dir_all(&tmp_dir).expect("Should create");
        run_hts_cli(&vec![
            CString::new("https://www.example.com").unwrap(),
            CString::new("-w").unwrap(),
            CString::new("--quiet").unwrap(),
            CString::new("--path").unwrap(),
            CString::new(tmp_dir.to_str().unwrap()).unwrap(),
        ]);
        std::fs::remove_dir_all(&tmp_dir).expect("Should remove");
    }

}
