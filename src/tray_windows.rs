//! A native notification area icon. HID work stays off the Win32 message loop.
use anyhow::Result;
use std::{
    process::Command,
    sync::{Arc, mpsc},
    time::Duration,
};
use tray_icon::{
    Icon, MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::WindowId,
};

enum Event {
    Open,
    Refresh,
    Quit,
    Status(String),
}

struct Indicator {
    icon: TrayIcon,
    label: MenuItem,
    refresh: mpsc::SyncSender<()>,
}

impl ApplicationHandler<Event> for Indicator {
    fn resumed(&mut self, _: &ActiveEventLoop) {}
    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
    fn user_event(&mut self, el: &ActiveEventLoop, event: Event) {
        match event {
            Event::Quit => el.exit(),
            Event::Refresh => {
                let _ = self.refresh.try_send(());
            }
            Event::Open => {
                if let Ok(exe) = std::env::current_exe() {
                    let desktop = exe.with_file_name("Hator Studio.exe");
                    let _ = Command::new(if desktop.is_file() { desktop } else { exe }).spawn();
                }
            }
            Event::Status(text) => {
                self.label.set_text(&text);
                let _ = self.icon.set_tooltip(Some(&text));
            }
        }
    }
}

pub fn run() -> Result<()> {
    let el = EventLoop::<Event>::with_user_event().build()?;
    el.set_control_flow(ControlFlow::Wait);
    let label = MenuItem::new("Hator Studio", false, None);
    let open = MenuItem::with_id("open", "Open Hator Studio", true, None);
    let update = MenuItem::with_id("refresh", "Refresh", true, None);
    let quit = MenuItem::with_id("quit", "Quit indicator", true, None);
    let menu = Menu::with_items(&[&label, &open, &update, &quit])?;
    let img = eframe::icon_data::from_png_bytes(include_bytes!("../assets/hator-studio.png"))?;
    let icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip("Hator Studio")
        .with_icon(Icon::from_rgba(img.rgba, img.width, img.height)?)
        .build()?;

    let proxy = el.create_proxy();
    MenuEvent::set_event_handler(Some(Arc::new(move |e| {
        let _ = proxy.send_event(match e.id.0.as_str() {
            "open" => Event::Open,
            "refresh" => Event::Refresh,
            "quit" => Event::Quit,
            _ => return,
        });
    })));
    let proxy = el.create_proxy();
    TrayIconEvent::set_event_handler(Some(move |e| {
        if matches!(
            e,
            TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            }
        ) {
            let _ = proxy.send_event(Event::Open);
        }
    }));
    let (refresh, rx) = mpsc::sync_channel(1);
    let proxy = el.create_proxy();
    std::thread::spawn(move || {
        loop {
            let text = crate::device::quick()
                .map(|q| q.to_string())
                .unwrap_or_else(|_| "Pulsar 3 Pro · Offline".into());
            if proxy.send_event(Event::Status(text)).is_err()
                || matches!(
                    rx.recv_timeout(Duration::from_secs(30)),
                    Err(mpsc::RecvTimeoutError::Disconnected)
                )
            {
                break;
            }
        }
    });
    el.run_app(&mut Indicator {
        icon,
        label,
        refresh,
    })?;
    Ok(())
}
