use egui::Ui;

pub fn add_item_row(ui: &mut Ui, hint: &str, id_source: &str) -> Option<String> {
    let mut result = None;
    let id = ui.make_persistent_id(id_source);
    let mut buf: String = ui.data_mut(|d| d.get_temp_mut_or_default::<String>(id).clone());

    ui.horizontal(|ui| {
        let resp = ui.add(
            egui::TextEdit::singleline(&mut buf)
                .hint_text(hint)
                .desired_width(180.0),
        );
        
        let submit = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let clicked = ui.button("Add").clicked();
        if (submit || clicked) && !buf.trim().is_empty() {
            result = Some(std::mem::take(&mut buf));
        }
    });

    ui.data_mut(|d| d.insert_temp(id, buf));
    result
}
