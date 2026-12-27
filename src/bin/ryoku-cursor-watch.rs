use anyhow::{Result, ensure};
use std::{
    io::{BufRead, BufReader},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
fn main() -> Result<()> {
    let sync = ryoku_tools::home()?.join(".local/bin/ryoku-cursor-sync");
    let mut child=Command::new("dbus-monitor").args(["--system",
 "type='signal',interface='org.freedesktop.login1.Manager',member='PrepareForSleep'",
 "type='signal',interface='org.freedesktop.login1.Session',member='Unlock'",
 "type='signal',interface='org.freedesktop.login1.Session',member='Lock'",
 "type='signal',interface='org.freedesktop.DBus.Properties',member='PropertiesChanged',arg0='org.freedesktop.login1.Session'"]).stdout(Stdio::piped()).spawn()?;
    let mut last = None::<Instant>;
    let mut trigger = |delay| {
        if delay == 0 && last.is_some_and(|t| t.elapsed() < Duration::from_millis(200)) {
            return;
        }
        thread::sleep(Duration::from_millis(delay));
        let _ = Command::new(&sync).output();
        last = Some(Instant::now());
    };
    let mut pending = "";
    for line in BufReader::new(child.stdout.take().unwrap()).lines() {
        let l = line?;
        if l.contains("member=PrepareForSleep") {
            pending = "sleep"
        } else if l.contains("member=PropertiesChanged") {
            pending = "props"
        } else if l.contains("member=Unlock") || pending == "sleep" && l.contains("boolean false") {
            pending = "";
            trigger(0);
            trigger(300)
        } else if l.contains("member=Lock") {
            pending = "";
            trigger(500)
        } else if pending == "props" && l.contains("\"LockedHint\"") {
            pending = "hint"
        } else if pending == "hint" && l.contains("boolean ") {
            pending = "";
            trigger(300)
        }
    }
    ensure!(child.wait()?.success(), "dbus-monitor failed");
    Ok(())
}
