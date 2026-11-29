
/// O form fraPtz: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraPtz {
    pub form: Form,
    pub layBotoes: Layout,
    pub btnAbrir: Button,
    pub btnFalar: Button,
    pub pnlCorpo: Layout,
    pub layPresets: FlowLayout,
    pub btnPreset1: Button,
    pub btnPreset2: Button,
    pub btnPreset3: Button,
    pub btnPreset4: Button,
    pub btnPreset5: Button,
    pub btnPreset6: Button,
    pub btnPreset7: Button,
    pub btnPreset8: Button,
    pub btnPreset9: Button,
    pub btnPreset10: Button,
    pub btnPreset11: Button,
    pub btnPreset12: Button,
    pub btnEditarPosicoes: Button,
    pub layVelocidade: Layout,
    pub btnPosicoes: Button,
    pub btnRapida: Button,
    pub btnMedia: Button,
    pub btnLenta: Button,
    pub layTeclado: Layout,
    pub layZoom: Layout,
    pub btnZoomMais: Button,
    pub btnZoomMenos: Button,
    pub layPad: Layout,
    pub btnNO: Button,
    pub btnN: Button,
    pub btnNE: Button,
    pub btnO: Button,
    pub btnL: Button,
    pub btnSO: Button,
    pub btnS: Button,
    pub btnSE: Button,
    pub pnlFalaMsg: Panel,
    pub lblFalaMsg: Label,
    pub tmrTeto: Timer,
    pub tmrTestar: Timer,
    pub tmrFala: Timer,
    pub tmrFalaMsg: Timer,
    pub data: super::fraptz::Data,
}

/// Os componentes do fraPtz sem o estado, para o código fora dos handlers
/// (`FraPtz::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraPtzComponents {
    pub form: Form,
    pub layBotoes: Layout,
    pub btnAbrir: Button,
    pub btnFalar: Button,
    pub pnlCorpo: Layout,
    pub layPresets: FlowLayout,
    pub btnPreset1: Button,
    pub btnPreset2: Button,
    pub btnPreset3: Button,
    pub btnPreset4: Button,
    pub btnPreset5: Button,
    pub btnPreset6: Button,
    pub btnPreset7: Button,
    pub btnPreset8: Button,
    pub btnPreset9: Button,
    pub btnPreset10: Button,
    pub btnPreset11: Button,
    pub btnPreset12: Button,
    pub btnEditarPosicoes: Button,
    pub layVelocidade: Layout,
    pub btnPosicoes: Button,
    pub btnRapida: Button,
    pub btnMedia: Button,
    pub btnLenta: Button,
    pub layTeclado: Layout,
    pub layZoom: Layout,
    pub btnZoomMais: Button,
    pub btnZoomMenos: Button,
    pub layPad: Layout,
    pub btnNO: Button,
    pub btnN: Button,
    pub btnNE: Button,
    pub btnO: Button,
    pub btnL: Button,
    pub btnSO: Button,
    pub btnS: Button,
    pub btnSE: Button,
    pub pnlFalaMsg: Panel,
    pub lblFalaMsg: Label,
    pub tmrTeto: Timer,
    pub tmrTestar: Timer,
    pub tmrFala: Timer,
    pub tmrFalaMsg: Timer,
}

impl std::ops::Deref for FraPtz {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraPtz {
    /// Monta a instância de um fraPtz recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            layBotoes: Layout { id: handles::resolve(ui, root, "layBotoes", "Layout", &mut problems) },
            btnAbrir: Button { id: handles::resolve(ui, root, "btnAbrir", "Button", &mut problems) },
            btnFalar: Button { id: handles::resolve(ui, root, "btnFalar", "Button", &mut problems) },
            pnlCorpo: Layout { id: handles::resolve(ui, root, "pnlCorpo", "Layout", &mut problems) },
            layPresets: FlowLayout { id: handles::resolve(ui, root, "layPresets", "FlowLayout", &mut problems) },
            btnPreset1: Button { id: handles::resolve(ui, root, "btnPreset1", "Button", &mut problems) },
            btnPreset2: Button { id: handles::resolve(ui, root, "btnPreset2", "Button", &mut problems) },
            btnPreset3: Button { id: handles::resolve(ui, root, "btnPreset3", "Button", &mut problems) },
            btnPreset4: Button { id: handles::resolve(ui, root, "btnPreset4", "Button", &mut problems) },
            btnPreset5: Button { id: handles::resolve(ui, root, "btnPreset5", "Button", &mut problems) },
            btnPreset6: Button { id: handles::resolve(ui, root, "btnPreset6", "Button", &mut problems) },
            btnPreset7: Button { id: handles::resolve(ui, root, "btnPreset7", "Button", &mut problems) },
            btnPreset8: Button { id: handles::resolve(ui, root, "btnPreset8", "Button", &mut problems) },
            btnPreset9: Button { id: handles::resolve(ui, root, "btnPreset9", "Button", &mut problems) },
            btnPreset10: Button { id: handles::resolve(ui, root, "btnPreset10", "Button", &mut problems) },
            btnPreset11: Button { id: handles::resolve(ui, root, "btnPreset11", "Button", &mut problems) },
            btnPreset12: Button { id: handles::resolve(ui, root, "btnPreset12", "Button", &mut problems) },
            btnEditarPosicoes: Button { id: handles::resolve(ui, root, "btnEditarPosicoes", "Button", &mut problems) },
            layVelocidade: Layout { id: handles::resolve(ui, root, "layVelocidade", "Layout", &mut problems) },
            btnPosicoes: Button { id: handles::resolve(ui, root, "btnPosicoes", "Button", &mut problems) },
            btnRapida: Button { id: handles::resolve(ui, root, "btnRapida", "Button", &mut problems) },
            btnMedia: Button { id: handles::resolve(ui, root, "btnMedia", "Button", &mut problems) },
            btnLenta: Button { id: handles::resolve(ui, root, "btnLenta", "Button", &mut problems) },
            layTeclado: Layout { id: handles::resolve(ui, root, "layTeclado", "Layout", &mut problems) },
            layZoom: Layout { id: handles::resolve(ui, root, "layZoom", "Layout", &mut problems) },
            btnZoomMais: Button { id: handles::resolve(ui, root, "btnZoomMais", "Button", &mut problems) },
            btnZoomMenos: Button { id: handles::resolve(ui, root, "btnZoomMenos", "Button", &mut problems) },
            layPad: Layout { id: handles::resolve(ui, root, "layPad", "Layout", &mut problems) },
            btnNO: Button { id: handles::resolve(ui, root, "btnNO", "Button", &mut problems) },
            btnN: Button { id: handles::resolve(ui, root, "btnN", "Button", &mut problems) },
            btnNE: Button { id: handles::resolve(ui, root, "btnNE", "Button", &mut problems) },
            btnO: Button { id: handles::resolve(ui, root, "btnO", "Button", &mut problems) },
            btnL: Button { id: handles::resolve(ui, root, "btnL", "Button", &mut problems) },
            btnSO: Button { id: handles::resolve(ui, root, "btnSO", "Button", &mut problems) },
            btnS: Button { id: handles::resolve(ui, root, "btnS", "Button", &mut problems) },
            btnSE: Button { id: handles::resolve(ui, root, "btnSE", "Button", &mut problems) },
            pnlFalaMsg: Panel { id: handles::resolve(ui, root, "pnlFalaMsg", "Panel", &mut problems) },
            lblFalaMsg: Label { id: handles::resolve(ui, root, "lblFalaMsg", "Label", &mut problems) },
            tmrTeto: Timer { id: handles::resolve(ui, root, "tmrTeto", "Timer", &mut problems) },
            tmrTestar: Timer { id: handles::resolve(ui, root, "tmrTestar", "Timer", &mut problems) },
            tmrFala: Timer { id: handles::resolve(ui, root, "tmrFala", "Timer", &mut problems) },
            tmrFalaMsg: Timer { id: handles::resolve(ui, root, "tmrFalaMsg", "Timer", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraPtz não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraPtzComponents {
            form: instance.form,
            layBotoes: instance.layBotoes,
            btnAbrir: instance.btnAbrir,
            btnFalar: instance.btnFalar,
            pnlCorpo: instance.pnlCorpo,
            layPresets: instance.layPresets,
            btnPreset1: instance.btnPreset1,
            btnPreset2: instance.btnPreset2,
            btnPreset3: instance.btnPreset3,
            btnPreset4: instance.btnPreset4,
            btnPreset5: instance.btnPreset5,
            btnPreset6: instance.btnPreset6,
            btnPreset7: instance.btnPreset7,
            btnPreset8: instance.btnPreset8,
            btnPreset9: instance.btnPreset9,
            btnPreset10: instance.btnPreset10,
            btnPreset11: instance.btnPreset11,
            btnPreset12: instance.btnPreset12,
            btnEditarPosicoes: instance.btnEditarPosicoes,
            layVelocidade: instance.layVelocidade,
            btnPosicoes: instance.btnPosicoes,
            btnRapida: instance.btnRapida,
            btnMedia: instance.btnMedia,
            btnLenta: instance.btnLenta,
            layTeclado: instance.layTeclado,
            layZoom: instance.layZoom,
            btnZoomMais: instance.btnZoomMais,
            btnZoomMenos: instance.btnZoomMenos,
            layPad: instance.layPad,
            btnNO: instance.btnNO,
            btnN: instance.btnN,
            btnNE: instance.btnNE,
            btnO: instance.btnO,
            btnL: instance.btnL,
            btnSO: instance.btnSO,
            btnS: instance.btnS,
            btnSE: instance.btnSE,
            pnlFalaMsg: instance.pnlFalaMsg,
            lblFalaMsg: instance.lblFalaMsg,
            tmrTeto: instance.tmrTeto,
            tmrTestar: instance.tmrTestar,
            tmrFala: instance.tmrFala,
            tmrFalaMsg: instance.tmrFalaMsg,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraPtz aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraPtz chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraPtzComponents> {
        ui.form_components(ui.find_path("fraPtz")?)
    }

    /// Cria o fraPtz (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraPtz")
    }

    /// Cria mais um fraPtz dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraPtz`, `fraPtz2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraPtzComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraPtz")?;
        let name = ui.free_name_in(parent, "fraPtz");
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

    /// Os componentes de uma instância do fraPtz (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraPtzComponents> {
        ui.form_components(root)
    }

    /// O fraPtz aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraPtz, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraPtz> {
        ui.form_instance(ui.find_path("fraPtz")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraPtz> {
        let form = ui.find_path("fraPtz")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnAbrir" => Some(self.btnAbrir),
            "btnFalar" => Some(self.btnFalar),
            "btnPreset1" => Some(self.btnPreset1),
            "btnPreset2" => Some(self.btnPreset2),
            "btnPreset3" => Some(self.btnPreset3),
            "btnPreset4" => Some(self.btnPreset4),
            "btnPreset5" => Some(self.btnPreset5),
            "btnPreset6" => Some(self.btnPreset6),
            "btnPreset7" => Some(self.btnPreset7),
            "btnPreset8" => Some(self.btnPreset8),
            "btnPreset9" => Some(self.btnPreset9),
            "btnPreset10" => Some(self.btnPreset10),
            "btnPreset11" => Some(self.btnPreset11),
            "btnPreset12" => Some(self.btnPreset12),
            "btnEditarPosicoes" => Some(self.btnEditarPosicoes),
            "btnPosicoes" => Some(self.btnPosicoes),
            "btnRapida" => Some(self.btnRapida),
            "btnMedia" => Some(self.btnMedia),
            "btnLenta" => Some(self.btnLenta),
            "btnZoomMais" => Some(self.btnZoomMais),
            "btnZoomMenos" => Some(self.btnZoomMenos),
            "btnNO" => Some(self.btnNO),
            "btnN" => Some(self.btnN),
            "btnNE" => Some(self.btnNE),
            "btnO" => Some(self.btnO),
            "btnL" => Some(self.btnL),
            "btnSO" => Some(self.btnSO),
            "btnS" => Some(self.btnS),
            "btnSE" => Some(self.btnSE),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O FlowLayout deste form com o nome (`None` se não há um FlowLayout com ele).
    pub fn find_flow_layout(&self, name: &str) -> Option<FlowLayout> {
        match name {
            "layPresets" => Some(self.layPresets),
            _ => None,
        }
    }

    /// O FlowLayout que disparou o evento (`None` se o `sender` não é um FlowLayout deste form).
    pub fn sender_as_flow_layout(&self, ui: &Ui, sender: ComponentId) -> Option<FlowLayout> {
        self.find_flow_layout(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblFalaMsg" => Some(self.lblFalaMsg),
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
            "layBotoes" => Some(self.layBotoes),
            "pnlCorpo" => Some(self.pnlCorpo),
            "layVelocidade" => Some(self.layVelocidade),
            "layTeclado" => Some(self.layTeclado),
            "layZoom" => Some(self.layZoom),
            "layPad" => Some(self.layPad),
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
            "pnlFalaMsg" => Some(self.pnlFalaMsg),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmrTeto" => Some(self.tmrTeto),
            "tmrTestar" => Some(self.tmrTestar),
            "tmrFala" => Some(self.tmrFala),
            "tmrFalaMsg" => Some(self.tmrFalaMsg),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }
}
