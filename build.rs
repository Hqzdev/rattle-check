fn main() {
    // Directory embedding cannot infer newly added skill resources on stable Rust.
    println!("cargo:rerun-if-changed=skills");
}
