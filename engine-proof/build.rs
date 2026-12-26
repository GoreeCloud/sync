//! Builds the rules in Codi and links them. CODI names the compiler, or RULES_DIR a folder with a finished librules.a.
// SPDX-License-Identifier: Apache-2.0
use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=rules/rules.codi");
    println!("cargo:rerun-if-env-changed=CODI");
    println!("cargo:rerun-if-env-changed=RULES_DIR");
    let dir = env::var_os("RULES_DIR").map(PathBuf::from).unwrap_or_else(|| {
        let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
        let codi = env::var_os("CODI").expect("set CODI to the Codi compiler");
        let ok = Command::new(codi).args(["build", "rules/rules.codi", "--library", "-o"]).arg(&out).status().expect("Codi did not start").success();
        assert!(ok, "Codi could not build the rules");
        out
    });
    println!("cargo:rustc-link-search=native={}", dir.display());
    // Codi makes shared libraries for Android.
    println!("cargo:rustc-link-lib={}=rules", if env::var("CARGO_CFG_TARGET_OS").unwrap() == "android" { "dylib" } else { "static" });
    println!("cargo:rustc-link-lib=m");
}
