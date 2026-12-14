//#[cfg(...)] on modules: conditional compilation
//only one of the two `current` modules below exists in any build
//the other one is not compiled at all, so it may use code that only exists on its platform
//with the file form this would be:
//#[cfg(target_os = "windows")]
//mod windows;

#[cfg(target_os = "windows")]
mod current {
    pub fn spooler_name() -> String {
        return "Windows Print Spooler".to_string();
    }
}

#[cfg(not(target_os = "windows"))]
mod current {
    pub fn spooler_name() -> String {
        return "CUPS".to_string();
    }
}

//callers write `printer::platform::spooler_name()` and never see which module was compiled
pub use current::spooler_name;
