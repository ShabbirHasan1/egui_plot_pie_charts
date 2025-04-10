use eframe::{NativeOptions, egui};
use egui_extras::{Size, StripBuilder};
use egui_plot_pie_charts::PieChart;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([600.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Pie charts",
        options,
        Box::new(|ctx| Ok(Box::new(PieCharts::new(ctx)))),
    )?;

    Ok(())
}

struct PieCharts {
    pie_charts: Vec<PieChart>,
}

impl Default for PieCharts {
    fn default() -> Self {
        let data: Vec<_> = (0..8)
            .map(|i| (0.125, format!("{}: 12.5%", i + 1)))
            .collect();

        let pie_charts = vec![
            PieChart::new("First", &[(15.0, "25%"), (45.0, "75%")]),
            PieChart::new("Second", &data),
            PieChart::new(
                "Third",
                &[
                    (600.0, "Big"),
                    (200.0, "Small"),
                    (600.0, "Also Big"),
                    (400.0, "Medium"),
                ],
            ),
            PieChart::new("Fourth", &[(14.0, "100%")]),
        ];

        Self { pie_charts }
    }
}

impl PieCharts {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }

    fn show(&mut self, ui: &mut egui::Ui) {
        StripBuilder::new(ui)
            .sizes(Size::remainder(), 2)
            .vertical(|mut strip| {
                strip.strip(|builder| {
                    builder.sizes(Size::remainder(), 2).horizontal(|mut strip| {
                        strip.cell(|ui| {
                            self.pie_charts[0].show(ui);
                        });
                        strip.cell(|ui| {
                            self.pie_charts[1].show(ui);
                        });
                    });
                });

                strip.strip(|builder| {
                    builder.sizes(Size::remainder(), 2).horizontal(|mut strip| {
                        strip.cell(|ui| {
                            self.pie_charts[2].show(ui);
                        });
                        strip.cell(|ui| {
                            self.pie_charts[3].show(ui);
                        });
                    });
                });
            });
    }
}

impl eframe::App for PieCharts {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let central_panel = egui::CentralPanel::default();
        central_panel.show(ctx, |ui| self.show(ui));
    }
}
