fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("comp.rs.ico");
        res.compile().unwrap();
    }
}
