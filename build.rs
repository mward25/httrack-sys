use std::{env, path::PathBuf};

fn main() {
    let mut files = vec![
        // "src/httrack/fuzz/fuzz-url.c",
        // "src/httrack/fuzz/fuzz-unescape.c",
        // "src/httrack/fuzz/fuzz-sitemap.c",
        // "src/httrack/fuzz/fuzz-singlefile.c",
        // "src/httrack/fuzz/fuzz-meta.c",
        // "src/httrack/fuzz/fuzz-idna.c",
        // "src/httrack/fuzz/fuzz-htsparse.c",
        // "src/httrack/fuzz/fuzz-header.c",
        // "src/httrack/fuzz/fuzz-filters.c",
        // "src/httrack/fuzz/fuzz-entities.c",
        // "src/httrack/fuzz/fuzz-codepage.c",
        // "src/httrack/fuzz/fuzz-charset.c",
        // "src/httrack/fuzz/fuzz-cachendx.c",
        // "src/httrack/fuzz/fuzz-arc.c",
        // "src/httrack/tests/chainplug.c",
        // "src/httrack/tests/pubheaderlayout.c",
        // "src/httrack/tests/printnumprobe.c",
        // "src/httrack/tests/nopieprobe.c",
        // "src/httrack/tests/stringoom.c",
        // "src/httrack/tests/stderrwrap.c",
        // "src/httrack/tests/mirrorverdict.c",
        // "src/httrack/tests/unlinkfail.c",
        // "src/httrack/tests/threadattrfail.c",
        // "src/httrack/tests/stopresume.c",
        // "src/httrack/tests/sendheadrefuse.c",
        // "src/httrack/tests/seekfail.c",
        // "src/httrack/tests/renamefail.c",
        // "src/httrack/tests/nobacktrace.c",
        // "src/httrack/tests/gaistall.c",
        // "src/httrack/tests/ftpcancel.c",
        // "src/httrack/tests/closetrack.c",
        // "src/httrack/tests/altstackprobe.c",
        // "src/httrack/libtest/example-main.c",
        // "src/httrack/libtest/callbacks-example-simple.c",
        // "src/httrack/libtest/callbacks-example-log.c",
        // "src/httrack/libtest/callbacks-example-listlinks.c",
        // "src/httrack/libtest/callbacks-example-filenameiisbug.c",
        // "src/httrack/libtest/callbacks-example-filename2.c",
        // "src/httrack/libtest/callbacks-example-filename.c",
        // "src/httrack/libtest/callbacks-example-displayheader.c",
        // "src/httrack/libtest/callbacks-example-contentfilter.c",
        // "src/httrack/libtest/callbacks-example-changecontent.c",
        // "src/httrack/libtest/callbacks-example-baselinks.c",
        // "src/httrack/tools/httrack-launcher.c",
        "src/httrack/src/htsbacktrace.c",
        // "src/httrack/src/httrack.c",
        // "src/httrack/src/htsweb.c",
        // "src/httrack/src/htsserver.c",
        "src/httrack/src/md5.c",
        "src/httrack/src/htssniff.c",
        "src/httrack/src/htsescape.c",
        "src/httrack/src/htsencoding.c",
        "src/httrack/src/punycode.c",
        "src/httrack/src/htscharset.c",
        "src/httrack/src/htsmodules.c",
        "src/httrack/src/htsconcat.c",
        "src/httrack/src/htswrap.c",
        "src/httrack/src/htszlib.c",
        "src/httrack/src/htsproxy.c",
        "src/httrack/src/htssitemap.c",
        "src/httrack/src/htssinglefile.c",
        "src/httrack/src/htschanges.c",
        "src/httrack/src/htswarc.c",
        "src/httrack/src/htscodec.c",
        "src/httrack/src/htsnet.c",
        "src/httrack/src/htsmd5.c",
        "src/httrack/src/htscrashtest.c",
        "src/httrack/src/htsbauth.c",
        "src/httrack/src/htsindex.c",
        "src/httrack/src/htsthread.c",
        "src/httrack/src/htsalias.c",
        "src/httrack/src/htswizard.c",
        "src/httrack/src/htsrandom.c",
        "src/httrack/src/htstools.c",
        "src/httrack/src/htsrobots.c",
        "src/httrack/src/htsname.c",
        "src/httrack/src/htscoremain.c",
        "src/httrack/src/htsdate.c",
        "src/httrack/src/htsurlport.c",
        "src/httrack/src/htslib.c",
        "src/httrack/src/htshelp.c",
        "src/httrack/src/htscmdline.c",
        "src/httrack/src/htshash.c",
        "src/httrack/src/htsftp.c",
        "src/httrack/src/htsfilters.c",
        "src/httrack/src/htscatchurl.c",
        "src/httrack/src/htswizard_selftest.c",
        "src/httrack/src/htswarc_selftest.c",
        "src/httrack/src/htsparse_selftest.c",
        "src/httrack/src/htsopt_selftest.c",
        "src/httrack/src/htsnet_selftest.c",
        "src/httrack/src/htsname_selftest.c",
        "src/httrack/src/htsmime_selftest.c",
        "src/httrack/src/htslib_selftest.c",
        "src/httrack/src/htsio_selftest.c",
        "src/httrack/src/htsheader_selftest.c",
        "src/httrack/src/htsfilters_selftest.c",
        "src/httrack/src/htsdns_selftest.c",
        "src/httrack/src/htscookie_selftest.c",
        "src/httrack/src/htscharset_selftest.c",
        "src/httrack/src/htscache_selftest.c",
        "src/httrack/src/htsback_selftest.c",
        "src/httrack/src/htsselftest_util.c",
        "src/httrack/src/htsselftest.c",
        "src/httrack/src/htscache.c",
        "src/httrack/src/htsback.c",
        "src/httrack/src/htsparse.c",
        "src/httrack/src/htscore.c",
        "src/httrack/src/proxy/store.c",
        "src/httrack/src/proxy/proxytrack.c",
        // "src/httrack/src/proxy/main.c",
        // "src/httrack/src/minizip/iowin32.c",
        "src/httrack/src/minizip/zip.c",
        "src/httrack/src/minizip/unzip.c",
        "src/httrack/src/minizip/mztools.c",
        "src/httrack/src/minizip/ioapi.c",
        "src/httrack/src/coucal/tests.c",
        "src/httrack/src/coucal/sample.c",
        "src/httrack/src/coucal/coucal.c",
    ];
    let include_dirs = vec![
        "src/httrack",
        "src/httrack/src",
        "src/httrack/src/coucal/",
    ];
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        files.push("src/httrack/src/minizip/iowin32.c");
    } else {
        println!("cargo:rustc-link-lib=pthread");
        println!("cargo:rustc-link-lib=dl");
        println!("cargo:rustc-link-lib=z");
        println!("cargo:rustc-link-lib=zstd");
        println!("cargo:rustc-link-lib=brotlidec");
        println!("cargo:rustc-link-lib=brotlicommon");
        println!("cargo:rustc-link-search=native=/usr/lib");
        println!("cargo:rustc-link-search=native=/usr/lib/x86_64-linux-gnu");
        println!("cargo:rustc-link-lib=ssl");
        println!("cargo:rustc-link-lib=crypto");
    }
    if std::env::var("HTTRACK_SYS_SKIP_BUILD").is_ok() {
        // Use an already-built/system library instead.
        println!("cargo:rustc-link-lib=httrack");
        if let Ok(dir) = std::env::var("HTTRACK_LIB_DIR") {
            println!("cargo:rustc-link-search=native={dir}");
        }
    } else {
        let mut builder = cc::Build::new();

        // Link deps.
        for var in [
            "DEP_Z_INCLUDE",
            "DEP_ZSTD_INCLUDE",
            "DEP_OPENSSL_INCLUDE",
            "DEP_BROTLI_INCLUDE"
        ] {
            if let Ok(path) = std::env::var(var) {
                builder.include(path);
            }
        }


        builder.files(files)
            .includes(&include_dirs)
            .compile("httrack");
    }

    let mut bindings = bindgen::Builder::default();
    for dir in include_dirs {
        bindings = bindings.clang_arg(format!("-I{dir}"));
    }
    let bindings = bindings.header("src/wrapper.h")
        .detect_include_paths(true)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .blocklist_item("IPPORT_RESERVED")
        // .raw_line("pub const IPPORT_RESERVED: u32 = 1024;")
        .wrap_unsafe_ops(true)
        .generate()
        .expect("Unable to generate bindings");
    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}
