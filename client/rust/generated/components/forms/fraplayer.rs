
/// O form fraPlayer: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraPlayer {
    pub form: Form,
    pub pnlPalco: Panel,
    pub fvVideo: FrameView,
    pub imgPrevia: Image,
    pub pnlAviso: Panel,
    pub lblAviso: Label,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub btnFixar: Button,
    pub lblHora: Label,
    pub lblTitulo: Label,
    pub pnlRodape: Panel,
    pub frRegua: Frame,
    pub layControles: Layout,
    pub btnTocar: Button,
    pub btnVelocidade: Button,
    pub btnSom: Button,
    pub btnHistorico: Button,
    pub btnEventos: Button,
    pub lblEstado: Label,
    pub frPtz: Frame,
    pub frPosicoes: Frame,
    pub pnlTiras: Panel,
    pub tmrOcultar: Timer,
    pub aoSaida: AudioOutput,
    pub tmrTiras: Timer,
    pub popVelocidade: Popover,
    pub btnVel1: Button,
    pub btnVel2: Button,
    pub btnVel4: Button,
    pub btnVel8: Button,
    pub btnVel16: Button,
    pub data: super::fraplayer::Data,
}

/// Os componentes do fraPlayer sem o estado, para o código fora dos handlers
/// (`FraPlayer::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraPlayerComponents {
    pub form: Form,
    pub pnlPalco: Panel,
    pub fvVideo: FrameView,
    pub imgPrevia: Image,
    pub pnlAviso: Panel,
    pub lblAviso: Label,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub btnFixar: Button,
    pub lblHora: Label,
    pub lblTitulo: Label,
    pub pnlRodape: Panel,
    pub frRegua: Frame,
    pub layControles: Layout,
    pub btnTocar: Button,
    pub btnVelocidade: Button,
    pub btnSom: Button,
    pub btnHistorico: Button,
    pub btnEventos: Button,
    pub lblEstado: Label,
    pub frPtz: Frame,
    pub frPosicoes: Frame,
    pub pnlTiras: Panel,
    pub tmrOcultar: Timer,
    pub aoSaida: AudioOutput,
    pub tmrTiras: Timer,
    pub popVelocidade: Popover,
    pub btnVel1: Button,
    pub btnVel2: Button,
    pub btnVel4: Button,
    pub btnVel8: Button,
    pub btnVel16: Button,
}

impl std::ops::Deref for FraPlayer {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraPlayer {
    /// Monta a instância de um fraPlayer recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlPalco: Panel { id: handles::resolve(ui, root, "pnlPalco", "Panel", &mut problems) },
            fvVideo: FrameView { id: handles::resolve(ui, root, "fvVideo", "FrameView", &mut problems) },
            imgPrevia: Image { id: handles::resolve(ui, root, "imgPrevia", "Image", &mut problems) },
            pnlAviso: Panel { id: handles::resolve(ui, root, "pnlAviso", "Panel", &mut problems) },
            lblAviso: Label { id: handles::resolve(ui, root, "lblAviso", "Label", &mut problems) },
            pnlTopo: Panel { id: handles::resolve(ui, root, "pnlTopo", "Panel", &mut problems) },
            btnVoltar: Button { id: handles::resolve(ui, root, "btnVoltar", "Button", &mut problems) },
            btnFixar: Button { id: handles::resolve(ui, root, "btnFixar", "Button", &mut problems) },
            lblHora: Label { id: handles::resolve(ui, root, "lblHora", "Label", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            pnlRodape: Panel { id: handles::resolve(ui, root, "pnlRodape", "Panel", &mut problems) },
            frRegua: Frame { id: handles::resolve(ui, root, "frRegua", "Frame", &mut problems) },
            layControles: Layout { id: handles::resolve(ui, root, "layControles", "Layout", &mut problems) },
            btnTocar: Button { id: handles::resolve(ui, root, "btnTocar", "Button", &mut problems) },
            btnVelocidade: Button { id: handles::resolve(ui, root, "btnVelocidade", "Button", &mut problems) },
            btnSom: Button { id: handles::resolve(ui, root, "btnSom", "Button", &mut problems) },
            btnHistorico: Button { id: handles::resolve(ui, root, "btnHistorico", "Button", &mut problems) },
            btnEventos: Button { id: handles::resolve(ui, root, "btnEventos", "Button", &mut problems) },
            lblEstado: Label { id: handles::resolve(ui, root, "lblEstado", "Label", &mut problems) },
            frPtz: Frame { id: handles::resolve(ui, root, "frPtz", "Frame", &mut problems) },
            frPosicoes: Frame { id: handles::resolve(ui, root, "frPosicoes", "Frame", &mut problems) },
            pnlTiras: Panel { id: handles::resolve(ui, root, "pnlTiras", "Panel", &mut problems) },
            tmrOcultar: Timer { id: handles::resolve(ui, root, "tmrOcultar", "Timer", &mut problems) },
            aoSaida: AudioOutput { id: handles::resolve(ui, root, "aoSaida", "AudioOutput", &mut problems) },
            tmrTiras: Timer { id: handles::resolve(ui, root, "tmrTiras", "Timer", &mut problems) },
            popVelocidade: Popover { id: handles::resolve(ui, root, "popVelocidade", "Popover", &mut problems) },
            btnVel1: Button { id: handles::resolve(ui, root, "btnVel1", "Button", &mut problems) },
            btnVel2: Button { id: handles::resolve(ui, root, "btnVel2", "Button", &mut problems) },
            btnVel4: Button { id: handles::resolve(ui, root, "btnVel4", "Button", &mut problems) },
            btnVel8: Button { id: handles::resolve(ui, root, "btnVel8", "Button", &mut problems) },
            btnVel16: Button { id: handles::resolve(ui, root, "btnVel16", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraPlayer não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraPlayerComponents {
            form: instance.form,
            pnlPalco: instance.pnlPalco,
            fvVideo: instance.fvVideo,
            imgPrevia: instance.imgPrevia,
            pnlAviso: instance.pnlAviso,
            lblAviso: instance.lblAviso,
            pnlTopo: instance.pnlTopo,
            btnVoltar: instance.btnVoltar,
            btnFixar: instance.btnFixar,
            lblHora: instance.lblHora,
            lblTitulo: instance.lblTitulo,
            pnlRodape: instance.pnlRodape,
            frRegua: instance.frRegua,
            layControles: instance.layControles,
            btnTocar: instance.btnTocar,
            btnVelocidade: instance.btnVelocidade,
            btnSom: instance.btnSom,
            btnHistorico: instance.btnHistorico,
            btnEventos: instance.btnEventos,
            lblEstado: instance.lblEstado,
            frPtz: instance.frPtz,
            frPosicoes: instance.frPosicoes,
            pnlTiras: instance.pnlTiras,
            tmrOcultar: instance.tmrOcultar,
            aoSaida: instance.aoSaida,
            tmrTiras: instance.tmrTiras,
            popVelocidade: instance.popVelocidade,
            btnVel1: instance.btnVel1,
            btnVel2: instance.btnVel2,
            btnVel4: instance.btnVel4,
            btnVel8: instance.btnVel8,
            btnVel16: instance.btnVel16,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraPlayer aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraPlayer chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraPlayerComponents> {
        ui.form_components(ui.find_path("fraPlayer")?)
    }

    /// Cria o fraPlayer (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraPlayer")
    }

    /// Cria mais um fraPlayer dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraPlayer`, `fraPlayer2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraPlayerComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraPlayer")?;
        let name = ui.free_name_in(parent, "fraPlayer");
        if let Err(e) = ui.set_name(root, &name).and_then(|_| ui.set_parent(root, Some(parent))) {
            ui.free(root);
            return Err(e);
        }
        // Como o componente Frame: sem `fill` próprio, transparente (G05).
        if matches!(ui.get_prop(root, "fill"), Ok(aylis::prelude::PropValue::Null)) {
            let _ = ui.set_prop(root, "fill", aylis::prelude::Color::TRANSPARENT);
        }
        ui.form_components(root).ok_or(aylis::prelude::Error::InvalidId)
    }

    /// Os componentes de uma instância do fraPlayer (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraPlayerComponents> {
        ui.form_components(root)
    }

    /// O fraPlayer aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraPlayer, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraPlayer> {
        ui.form_instance(ui.find_path("fraPlayer")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraPlayer> {
        let form = ui.find_path("fraPlayer")?;
        ui.form_instance_mut(form)
    }

    /// O AudioOutput deste form com o nome (`None` se não há um AudioOutput com ele).
    pub fn find_audio_output(&self, name: &str) -> Option<AudioOutput> {
        match name {
            "aoSaida" => Some(self.aoSaida),
            _ => None,
        }
    }

    /// O AudioOutput que disparou o evento (`None` se o `sender` não é um AudioOutput deste form).
    pub fn sender_as_audio_output(&self, ui: &Ui, sender: ComponentId) -> Option<AudioOutput> {
        self.find_audio_output(ui.name(sender)?)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnVoltar" => Some(self.btnVoltar),
            "btnFixar" => Some(self.btnFixar),
            "btnTocar" => Some(self.btnTocar),
            "btnVelocidade" => Some(self.btnVelocidade),
            "btnSom" => Some(self.btnSom),
            "btnHistorico" => Some(self.btnHistorico),
            "btnEventos" => Some(self.btnEventos),
            "btnVel1" => Some(self.btnVel1),
            "btnVel2" => Some(self.btnVel2),
            "btnVel4" => Some(self.btnVel4),
            "btnVel8" => Some(self.btnVel8),
            "btnVel16" => Some(self.btnVel16),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Frame deste form com o nome (`None` se não há um Frame com ele).
    pub fn find_frame(&self, name: &str) -> Option<Frame> {
        match name {
            "frRegua" => Some(self.frRegua),
            "frPtz" => Some(self.frPtz),
            "frPosicoes" => Some(self.frPosicoes),
            _ => None,
        }
    }

    /// O Frame que disparou o evento (`None` se o `sender` não é um Frame deste form).
    pub fn sender_as_frame(&self, ui: &Ui, sender: ComponentId) -> Option<Frame> {
        self.find_frame(ui.name(sender)?)
    }

    /// O FrameView deste form com o nome (`None` se não há um FrameView com ele).
    pub fn find_frame_view(&self, name: &str) -> Option<FrameView> {
        match name {
            "fvVideo" => Some(self.fvVideo),
            _ => None,
        }
    }

    /// O FrameView que disparou o evento (`None` se o `sender` não é um FrameView deste form).
    pub fn sender_as_frame_view(&self, ui: &Ui, sender: ComponentId) -> Option<FrameView> {
        self.find_frame_view(ui.name(sender)?)
    }

    /// O Image deste form com o nome (`None` se não há um Image com ele).
    pub fn find_image(&self, name: &str) -> Option<Image> {
        match name {
            "imgPrevia" => Some(self.imgPrevia),
            _ => None,
        }
    }

    /// O Image que disparou o evento (`None` se o `sender` não é um Image deste form).
    pub fn sender_as_image(&self, ui: &Ui, sender: ComponentId) -> Option<Image> {
        self.find_image(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblAviso" => Some(self.lblAviso),
            "lblHora" => Some(self.lblHora),
            "lblTitulo" => Some(self.lblTitulo),
            "lblEstado" => Some(self.lblEstado),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O Layout deste form com o nome (`None` se não há um Layout com ele).
    pub fn find_layout(&self, name: &str) -> Option<Layout> {
        match name {
            "layControles" => Some(self.layControles),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlPalco" => Some(self.pnlPalco),
            "pnlAviso" => Some(self.pnlAviso),
            "pnlTopo" => Some(self.pnlTopo),
            "pnlRodape" => Some(self.pnlRodape),
            "pnlTiras" => Some(self.pnlTiras),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O Popover deste form com o nome (`None` se não há um Popover com ele).
    pub fn find_popover(&self, name: &str) -> Option<Popover> {
        match name {
            "popVelocidade" => Some(self.popVelocidade),
            _ => None,
        }
    }

    /// O Popover que disparou o evento (`None` se o `sender` não é um Popover deste form).
    pub fn sender_as_popover(&self, ui: &Ui, sender: ComponentId) -> Option<Popover> {
        self.find_popover(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmrOcultar" => Some(self.tmrOcultar),
            "tmrTiras" => Some(self.tmrTiras),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }
}
