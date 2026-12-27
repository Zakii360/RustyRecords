fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_manifest::embed_manifest(embed_manifest::new_manifest("Zakii360.RustyRecords"))
            .expect("Could not embed the Windows application manifest");
    }

    println!("cargo:rerun-if-changed=build.rs");
}
