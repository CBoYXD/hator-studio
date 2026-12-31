use crate::device::quick;
use anyhow::{Context, Result};
use ksni::{blocking::TrayMethods, menu::StandardItem};
use std::{process::Command, sync::mpsc, time::Duration};

struct Indicator {
    title: String,
    signal: mpsc::Sender<bool>,
}

fn launch() {
    if let Ok(exe) = std::env::current_exe() {
        std::thread::spawn(move || {
            let _ = Command::new(exe).status();
        });
    }
}

impl ksni::Tray for Indicator {
    fn id(&self) -> String {
        "hator-studio".into()
    }
    fn title(&self) -> String {
        self.title.clone()
    }
    fn icon_name(&self) -> String {
        "hator-studio".into()
    }
    fn activate(&mut self, _: i32, _: i32) {
        launch()
    }
    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: "Hator Studio".into(),
            description: self.title.clone(),
            ..Default::default()
        }
    }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        vec![
            StandardItem {
                label: self.title(),
                enabled: false,
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Open Hator Studio".into(),
                activate: Box::new(|_| launch()),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Refresh".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.signal.send(true);
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Quit indicator".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.signal.send(false);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}
pub fn run() -> Result<()> {
    let (signal, rx) = mpsc::channel();
    let tray = Indicator {
        title: "Hator Studio".into(),
        signal,
    }
    .spawn()
    .context("No StatusNotifier host. On GNOME use the Hator Studio panel extension")?;
    while !tray.is_closed() {
        let title = quick()
            .map(|q| q.to_string())
            .unwrap_or_else(|_| "Pulsar 3 Pro · Offline".into());
        tray.update(|t| t.title = title);
        if matches!(
            rx.recv_timeout(Duration::from_secs(30)),
            Ok(false) | Err(mpsc::RecvTimeoutError::Disconnected)
        ) {
            break;
        }
    }
    Ok(())
}
