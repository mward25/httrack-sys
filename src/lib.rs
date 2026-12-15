#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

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
}
