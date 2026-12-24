
// The builder's own probe, appended on the runner only: the real clipboard after a real Clear().
#[cfg(test)]
mod probe_clear {
    use super::*;
    fn ps(script: &str) -> std::process::Child {
        std::process::Command::new("powershell").args(["-NoProfile", "-STA", "-Command", script]).spawn().unwrap()
    }
    fn listed() -> Vec<String> {
        let _open = open_clipboard().unwrap();
        raw::EnumFormats::new().map(|f| format!("{f} {}", raw::format_name_big(f).unwrap_or_default())).collect()
    }
    #[test]
    fn probe() {
        let clear = "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Clipboard]::SetText('words'); [System.Windows.Forms.Clipboard]::Clear()";
        for (when, tail) in [("after PowerShell ended", ""), ("while PowerShell still runs", "; Start-Sleep 40")] {
            let mut child = ps(&format!("{clear}{tail}"));
            if tail.is_empty() {
                child.wait().unwrap();
            } else {
                std::thread::sleep(std::time::Duration::from_secs(15));
            }
            println!("PROBE {when}: listed {:?}", listed());
            let saved = SavedClipboard::take();
            println!("PROBE {when}: GSpot {}", if saved.is_some() { "goes on" } else { "refuses" });
            if let Some(mut saved) = saved {
                ps("Set-Clipboard 'something else'").wait().unwrap();
                println!("PROBE {when}: with another copy made, listed {:?}", listed());
                let back = saved.put_back();
                println!("PROBE {when}: put back {back}, listed {:?}", listed());
            }
            let _ = child.kill();
        }
    }
}
