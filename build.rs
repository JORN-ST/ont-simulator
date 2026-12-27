use std::{env, fs, path::PathBuf, process::Command};

fn run(cmd: &mut Command) {
    let code = cmd.status().expect("failed to launch CMake");
    assert!(code.success(), "native libtrModern build failed");
}

fn define(header: &str, name: &str) -> usize {
    header
        .lines()
        .find_map(|line| {
            let mut words = line.split_whitespace();
            if words.next() == Some("#define") && words.next() == Some(name) {
                words.next()?.parse().ok()
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("missing integer define {name}"))
}

fn main() {
    println!("cargo:rerun-if-env-changed=LIBTRMODERN_DIR");
    println!("cargo:rerun-if-env-changed=LIBTRMODERN_CC");
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let src = env::var_os("LIBTRMODERN_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join(".deps/libtrmodern"))
        .canonicalize()
        .expect("run bash scripts/fetch-libtrmodern.sh or set LIBTRMODERN_DIR");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let build = out.join("native");
    for path in ["CMakeLists.txt", "cmake", "include", "src"] {
        println!("cargo:rerun-if-changed={}", src.join(path).display());
    }
    let header = fs::read_to_string(src.join("include/libtrModern/model_generated.h"))
        .expect("C model header");
    assert!(
        header.contains("trm_compact_params"),
        "incompatible model ABI"
    );
    fs::write(
        out.join("model_constants.rs"),
        format!(
            "pub const PARAM_COUNT: usize = {};\npub const POOL_BYTES: usize = {};\n",
            define(&header, "TRM_PARAM_COUNT"),
            define(&header, "TRM_POOL_BYTES")
        ),
    )
    .unwrap();
    let mut cmd = Command::new("cmake");
    cmd.arg("-S").arg(&src).arg("-B").arg(&build).args([
        "-DTRM_CPP=OFF",
        "-DTRMODERN_WITH_SQLITE=OFF",
        "-DTRM_MODEL=FULL",
        "-DBUILD_SHARED_LIBS=OFF",
        "-DCMAKE_POSITION_INDEPENDENT_CODE=ON",
        "-DCMAKE_BUILD_TYPE=Release",
    ]);
    if let Some(cc) = env::var_os("LIBTRMODERN_CC") {
        cmd.arg(format!(
            "-DCMAKE_C_COMPILER={}",
            PathBuf::from(cc).display()
        ));
    } else if env::var("TARGET").unwrap() != env::var("HOST").unwrap() {
        panic!("cross build requires LIBTRMODERN_CC with the target C compiler");
    }
    run(&mut cmd);
    run(Command::new("cmake").arg("--build").arg(&build).args([
        "--target",
        "trmodern",
        "--parallel",
        "2",
    ]));
    assert!(
        build.join("libtrmodern.a").is_file(),
        "native static archive not found"
    );
    println!("cargo:rustc-link-search=native={}", build.display());
    println!("cargo:rustc-link-lib=static=trmodern");
}
