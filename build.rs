fn main() {
    #[cfg(feature = "slint-ui")]
    slint_build::compile("ui/main.slint").unwrap();
}
