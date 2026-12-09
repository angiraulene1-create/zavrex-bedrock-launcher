fn main() {
    // Compile the C++ helper
    cc::Build::new()
        .cpp(true)
        .file("cpp/backend.cpp")
        .flag_if_supported("-std=c++17")
        .compile("mc_backend");

    println!("cargo:rerun-if-changed=cpp/backend.cpp");
    println!("cargo:rerun-if-changed=cpp/backend.hpp");
}
