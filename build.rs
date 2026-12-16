use bindgen::callbacks::{
    EnumVariantValue, IntKind, ItemInfo, ItemKind, MacroParsingBehavior, ParseCallbacks,
};
use std::collections::BTreeSet;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
const SYNTH_PREFIX: &str = "__xdna_bindgen_";
#[derive(Debug)]
struct ProbeCallbacks {
    seen_macros: Arc<Mutex<BTreeSet<String>>>,
    func_macros: Arc<Mutex<BTreeSet<String>>>,
    neg_int_macros: Arc<Mutex<BTreeSet<String>>>,
    enum_variants: Arc<Mutex<BTreeSet<String>>>,
}
impl ParseCallbacks for ProbeCallbacks {
    fn will_parse_macro(&self, name: &str) -> MacroParsingBehavior {
        self.seen_macros.lock().unwrap().insert(name.to_owned());
        MacroParsingBehavior::Default
    }
    fn int_macro(&self, name: &str, value: i64) -> Option<IntKind> {
        if value < 0 {
            self.neg_int_macros.lock().unwrap().insert(name.to_owned());
        }
        None
    }
    fn func_macro(&self, name: &str, _value: &[&[u8]]) {
        let base = name.split('(').next().unwrap_or(name);
        self.func_macros.lock().unwrap().insert(base.to_owned());
    }
    fn enum_variant_name(
        &self,
        _enum_name: Option<&str>,
        original_variant_name: &str,
        _variant_value: EnumVariantValue,
    ) -> Option<String> {
        self.enum_variants
            .lock()
            .unwrap()
            .insert(original_variant_name.to_owned());
        None
    }
}
#[derive(Debug)]
struct FinalCallbacks {
    ignored_macros: BTreeSet<String>,
}
impl ParseCallbacks for FinalCallbacks {
    fn will_parse_macro(&self, name: &str) -> MacroParsingBehavior {
        if self.ignored_macros.contains(name) {
            MacroParsingBehavior::Ignore
        } else {
            MacroParsingBehavior::Default
        }
    }
    fn item_name(&self, info: ItemInfo<'_>) -> Option<String> {
        if matches!(info.kind, ItemKind::Var) {
            info.name.strip_prefix(SYNTH_PREFIX).map(str::to_owned)
        } else {
            None
        }
    }
}
fn write_if_changed(path: &Path, content: &str) {
    if fs::read_to_string(path).ok().as_deref() != Some(content) {
        fs::write(path, content)
            .unwrap_or_else(|e| panic!("failed to write {}: {e}", path.display()));
    }
}
fn configure_builder(
    mut builder: bindgen::Builder,
    header_path: &Path,
    is_native: bool,
) -> bindgen::Builder {
    builder = builder
        .use_core()
        .wrap_unsafe_ops(true)
        .allowlist_file(r"^(?:.*[/\\])?amdxdna_accel\.h$")
        .ignore_functions()
        .prepend_enum_name(false)
        .derive_debug(true)
        .derive_default(true)
        .derive_eq(true)
        .derive_partialeq(true);
    let parent = header_path.parent().filter(|p| !p.as_os_str().is_empty());
    if let Some(dir) = parent {
        builder = builder.clang_arg(format!("-I{}", dir.display()));
    }
    let has_sibling_drm = parent.is_some_and(|dir| dir.join("drm.h").is_file());
    if is_native && !has_sibling_drm {
        for dir in ["/usr/include/drm", "/usr/include/libdrm"] {
            let path = Path::new(dir);
            if path.join("drm.h").is_file() && parent != Some(path) {
                builder = builder.clang_arg(format!("-I{dir}"));
                break;
            }
        }
    }
    builder
}
fn main() {
    let manifest_dir =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"));
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR not set"));
    let host = env::var_os("HOST").expect("HOST not set");
    let target = env::var_os("TARGET").expect("TARGET not set");
    let is_native = host == target;
    let system_path = PathBuf::from("/usr/include/drm/amdxdna_accel.h");
    let header_path = if is_native && system_path.is_file() {
        system_path
    } else {
        manifest_dir.join("amdxdna_accel.h")
    };
    let header_str = header_path
        .to_str()
        .unwrap_or_else(|| panic!("non-UTF-8 header path: {}", header_path.display()));
    let escaped_header = header_str.replace('\\', "\\\\").replace('"', "\\\"");
    let base_wrapper = format!(
        "#include <linux/stddef.h>\n\
         #ifndef __counted_by\n\
         #define __counted_by(x)\n\
         #endif\n\
         #include \"{escaped_header}\"\n"
    );
    let seen_macros = Arc::new(Mutex::new(BTreeSet::new()));
    let func_macros = Arc::new(Mutex::new(BTreeSet::new()));
    let neg_int_macros = Arc::new(Mutex::new(BTreeSet::new()));
    let enum_variants = Arc::new(Mutex::new(BTreeSet::new()));
    configure_builder(
        bindgen::Builder::default().header_contents("probe_wrapper.h", &base_wrapper),
        &header_path,
        is_native,
    )
    .layout_tests(false)
    .generate_comments(false)
    .parse_callbacks(Box::new(ProbeCallbacks {
        seen_macros: Arc::clone(&seen_macros),
        func_macros: Arc::clone(&func_macros),
        neg_int_macros: Arc::clone(&neg_int_macros),
        enum_variants: Arc::clone(&enum_variants),
    }))
    .generate()
    .unwrap_or_else(|e| {
        panic!(
            "failed to probe bindings for {}: {e}",
            header_path.display()
        )
    });
    let seen_macros = seen_macros.lock().unwrap();
    let func_macros = func_macros.lock().unwrap();
    let neg_int_macros = neg_int_macros.lock().unwrap();
    let enum_variants = enum_variants.lock().unwrap();
    let ioctl_macros: BTreeSet<String> = seen_macros
        .iter()
        .filter(|name| {
            name.starts_with("DRM_IOCTL_AMDXDNA_")
                && !func_macros.contains(*name)
                && !enum_variants.contains(*name)
        })
        .cloned()
        .collect();
    let neg_const_macros: BTreeSet<String> = neg_int_macros
        .iter()
        .filter(|name| {
            (name.starts_with("AMDXDNA_") || name.starts_with("DRM_AMDXDNA_"))
                && !func_macros.contains(*name)
                && !enum_variants.contains(*name)
        })
        .cloned()
        .collect();
    let mut final_wrapper = base_wrapper;
    for name in &ioctl_macros {
        let _ = writeln!(
            final_wrapper,
            "#ifdef {name}\n\
             static const unsigned long {SYNTH_PREFIX}{name} = (unsigned long)(unsigned int)({name});\n\
             #endif"
        );
    }
    for name in &neg_const_macros {
        let _ = writeln!(
            final_wrapper,
            "#ifdef {name}\n\
             static const __typeof__({name}) {SYNTH_PREFIX}{name} = ({name});\n\
             #endif"
        );
    }
    let mut ignored_macros = BTreeSet::new();
    ignored_macros.extend(ioctl_macros);
    ignored_macros.extend(neg_const_macros);
    ignored_macros.extend(enum_variants.iter().cloned());
    let wrapper_path = out_dir.join("wrapper.h");
    write_if_changed(&wrapper_path, &final_wrapper);
    let wrapper_str = wrapper_path
        .to_str()
        .expect("OUT_DIR wrapper path is not valid UTF-8");
    let bindings_path = out_dir.join("bindings.rs");
    let bindings = configure_builder(
        bindgen::Builder::default().header(wrapper_str),
        &header_path,
        is_native,
    )
    .clang_macro_fallback()
    .allowlist_var(format!("^{SYNTH_PREFIX}.*"))
    .layout_tests(true)
    .generate_comments(true)
    .parse_callbacks(Box::new(FinalCallbacks { ignored_macros }))
    .parse_callbacks(Box::new(
        bindgen::CargoCallbacks::new().rerun_on_header_files(false),
    ))
    .generate()
    .unwrap_or_else(|e| {
        panic!(
            "failed to generate bindings from {} (wrapper: {}): {e}",
            header_path.display(),
            wrapper_path.display()
        )
    });
    write_if_changed(&bindings_path, &bindings.to_string());
}
