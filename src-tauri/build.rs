fn main() {
    // Generate TypeScript bindings before build
    tauri_typegen::generate_at_build_time().expect("Failed to generate TypeScript bindings");
    tauri_build::build()
}
