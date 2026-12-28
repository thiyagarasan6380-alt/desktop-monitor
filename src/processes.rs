use eframe::egui::{self, vec2, Color32, RichText};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use sysinfo::{ProcessesToUpdate, System};

#[derive(Clone)]
struct Row {
    pid: u32,
    name: String,
    cpu: f32,    // percent of one core
    memory: u64, // bytes
}

#[derive(Default)]
pub struct Panel {
    rows: Arc<Mutex<Vec<Row>>>,
    search: String,
    by_memory: bool,
    confirm: Option<u32>,
}

impl Panel {
    pub fn start() -> Self {
        let panel = Self::default();
        let output = panel.rows.clone();

        std::thread::spawn(move || {
            let mut system = System::new().expect("system info unavailable");
            loop {
                system.refresh_processes(ProcessesToUpdate::All, true);
                let rows = system
                    .processes()
                    .iter()
                    .filter(|(_, p)| p.thread_kind().is_none())
                    .map(|(pid, p)| Row {
                        pid: pid.as_u32(),
                        name: p.name().to_string_lossy().into_owned(),
                        cpu: p.cpu_usage(),
                        memory: p.memory(),
                    })
                    .collect();
                *output.lock().unwrap() = rows;
                std::thread::sleep(Duration::from_secs(2));
            }
        });

        panel
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("Search...")
                    .desired_width(200.0),
            );
            ui.selectable_value(&mut self.by_memory, false, "CPU");
            ui.selectable_value(&mut self.by_memory, true, "Memory");
        });
        ui.add_space(8.0);

        let search = self.search.to_lowercase();
        let mut rows = self.rows.lock().unwrap().clone();
        rows.retain(|r| r.name.to_lowercase().contains(&search));
        if self.by_memory {
            rows.sort_by(|a, b| b.memory.cmp(&a.memory));
        } else {
            rows.sort_by(|a, b| b.cpu.total_cmp(&a.cpu));
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            for row in rows.iter().take(50) {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        vec2(170.0, 18.0),
                        egui::Label::new(&row.name).truncate(),
                    )
                    .on_hover_text(format!("PID {}", row.pid));
                    ui.label(RichText::new(format!("{:>5.1}%", row.cpu)).monospace());
                    let mib = row.memory as f64 / 1_048_576.0;
                    ui.label(RichText::new(format!("{mib:>6.0} MB")).monospace());

                    if self.confirm == Some(row.pid) {
                        let sure = RichText::new("Sure?").color(Color32::from_rgb(255, 80, 90));
                        if ui.button(sure).clicked() {
                            // Sends a polite "terminate" signal
                            let _ = Command::new("kill").arg(row.pid.to_string()).status();
                            self.confirm = None;
                        }
                    } else if ui.button("End").clicked() {
                        self.confirm = Some(row.pid);
                    }
                });
            }
        });
    }
}
