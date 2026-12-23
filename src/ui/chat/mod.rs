use eframe::egui::{self, Margin, Stroke};
use crate::model::CodeCraftModel;


mod composer;
mod header;
mod messages;


pub(super) fn provider_kind_str(kind: &crate::llm::LlmProviderKind) -> String {
    match format!("{kind:?}").to_lowercase().as_str() {
        s if s.contains("ollama") => "ollama".into(),
        s if s.contains("openai") || s.contains("openrouter") || s.contains("bonsai") => "openai".into(),
        _ => "auto".into(),
    }
}


pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
        let screen_w = ctx.screen_rect().width();
        let compact = screen_w > 0.0 && screen_w <= 960.0;
        let (min_w, def_w, max_w) = if compact {
            (170.0_f32, 220.0_f32, 240.0_f32)
        } else {
            let max_normal = if screen_w.is_finite() && screen_w > 0.0 {
                (screen_w * 0.45).max(330.0)
            } else {
                600.0
            };
            (220.0_f32, 330.0_f32, max_normal)
        };
        egui::SidePanel::right("chat_panel")
            .default_width(def_w)
            .width_range(min_w..=max_w)
            .resizable(true)
            .frame(egui::Frame::none().fill(crate::ui::theme::current(ctx).bg_chrome).inner_margin(Margin::symmetric(10.0, 8.0)).stroke(Stroke::new(1.0_f32, crate::ui::theme::current(ctx).border)))
            .show(ctx, |ui| {
                header::render_header(ui, ctx, m, compact, screen_w);
                composer::render_composer(ui, ctx, m, compact, screen_w);
                messages::render_messages(ui, ctx, m, compact, screen_w);
            });
}
