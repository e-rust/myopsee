
/// Um AudioOutput de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioOutput {
    pub id: ComponentId,
}

impl Handle for AudioOutput {
    fn id(&self) -> ComponentId {
        self.id
    }
}

/// Quem disparou um handler tipado (`sender: AudioOutput`): só um AudioOutput.
impl aylis::prelude::FromSender for AudioOutput {
    fn from_sender(ui: &Ui, id: ComponentId) -> Option<Self> {
        (ui.class_name(id) == Some("AudioOutput")).then_some(Self { id })
    }
}

impl AudioOutput {
    pub fn watch(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "watch").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_watch(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "watch", value)
    }
    pub fn on_devices_changed(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_devices_changed"))
    }
    pub fn set_on_devices_changed(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_devices_changed", Into::<String>::into(value))
    }
    pub fn devices(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "devices"))
    }
    pub fn set_devices(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "devices", Into::<String>::into(value))
    }
    pub fn default_device(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "default_device"))
    }
    pub fn set_default_device(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "default_device", Into::<String>::into(value))
    }
}
