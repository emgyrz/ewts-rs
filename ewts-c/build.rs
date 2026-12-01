extern crate cbindgen;

use cbindgen::Language;

use std::env;

fn main() {
    generate(Language::C);
    generate(Language::Cxx);
    generate(Language::Cython);
}

fn generate(lang: Language) {
    let crate_dir = env::var("CARGO_MANIFEST_DIR").unwrap();

    let fname = format!("ewts-{}.h", lang_as_str(lang));

    // "EwtsWarningKind_NotEwts" rather than a bare "NotEwts" in the global C namespace; C++ has `enum class`.
    let mut config = cbindgen::Config::default();
    config.enumeration.prefix_with_name = !matches!(lang, Language::Cxx);
    config.usize_is_size_t = true;
    // The C header also works from C++.
    config.cpp_compat = true;

    let bindings = cbindgen::Builder::new()
        .with_config(config)
        .with_crate(crate_dir)
        .with_language(lang)
        .generate()
        .unwrap_or_else(|_| panic!("Unable to generate bindings for {lang:?}"));

    bindings.write_to_file(&fname);
}

fn lang_as_str(lang: Language) -> &'static str {
    match lang {
        Language::C => "c",
        Language::Cxx => "cpp",
        Language::Cython => "cython",
    }
}
