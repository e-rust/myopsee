
/// O form fraDeteccao: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraDeteccao {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub cbCamera: ComboBox,
    pub lblTitulo: Label,
    pub layTrecho: Layout,
    pub lblInicio: Label,
    pub dtInicio: DateTimeEdit,
    pub segPeriodo: SegmentedControl,
    pub btnAnalisar: Button,
    pub sbAjuste: ScrollBox,
    pub laySens: Layout,
    pub lblSensValor: Label,
    pub lblSens: Label,
    pub tbLimiar: TrackBar,
    pub layEscala: Layout,
    pub lblPegaMais: Label,
    pub lblPegaMenos: Label,
    pub lblResumo: Label,
    pub layCena: Layout,
    pub lblCenaValor: Label,
    pub lblCena: Label,
    pub tbCena: TrackBar,
    pub lblCenaAjuda: Label,
    pub layDelta: Layout,
    pub lblDeltaValor: Label,
    pub lblDelta: Label,
    pub tbDelta: TrackBar,
    pub lblDeltaAjuda: Label,
    pub layGrade: Layout,
    pub segGrade: SegmentedControl,
    pub lblGrade: Label,
    pub layPasso: Layout,
    pub segPasso: SegmentedControl,
    pub lblPasso: Label,
    pub lblRefazer: Label,
    pub layAcoes: Layout,
    pub btnAplicar: Button,
    pub lblMsg: Label,
    pub pnlCurva: Panel,
    pub pnlQuadro: Panel,
    pub imgQuadro: Image,
    pub pnlCaixa: Panel,
    pub pnlSelo: Panel,
    pub lblSelo: Label,
    pub layZonas: Layout,
    pub btnZonas: Button,
    pub btnLimparZonas: Button,
    pub lblZonas: Label,
    pub data: super::fradeteccao::Data,
}

/// Os componentes do fraDeteccao sem o estado, para o código fora dos handlers
/// (`FraDeteccao::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraDeteccaoComponents {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub cbCamera: ComboBox,
    pub lblTitulo: Label,
    pub layTrecho: Layout,
    pub lblInicio: Label,
    pub dtInicio: DateTimeEdit,
    pub segPeriodo: SegmentedControl,
    pub btnAnalisar: Button,
    pub sbAjuste: ScrollBox,
    pub laySens: Layout,
    pub lblSensValor: Label,
    pub lblSens: Label,
    pub tbLimiar: TrackBar,
    pub layEscala: Layout,
    pub lblPegaMais: Label,
    pub lblPegaMenos: Label,
    pub lblResumo: Label,
    pub layCena: Layout,
    pub lblCenaValor: Label,
    pub lblCena: Label,
    pub tbCena: TrackBar,
    pub lblCenaAjuda: Label,
    pub layDelta: Layout,
    pub lblDeltaValor: Label,
    pub lblDelta: Label,
    pub tbDelta: TrackBar,
    pub lblDeltaAjuda: Label,
    pub layGrade: Layout,
    pub segGrade: SegmentedControl,
    pub lblGrade: Label,
    pub layPasso: Layout,
    pub segPasso: SegmentedControl,
    pub lblPasso: Label,
    pub lblRefazer: Label,
    pub layAcoes: Layout,
    pub btnAplicar: Button,
    pub lblMsg: Label,
    pub pnlCurva: Panel,
    pub pnlQuadro: Panel,
    pub imgQuadro: Image,
    pub pnlCaixa: Panel,
    pub pnlSelo: Panel,
    pub lblSelo: Label,
    pub layZonas: Layout,
    pub btnZonas: Button,
    pub btnLimparZonas: Button,
    pub lblZonas: Label,
}

impl std::ops::Deref for FraDeteccao {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraDeteccao {
    /// Monta a instância de um fraDeteccao recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlTopo: Panel { id: handles::resolve(ui, root, "pnlTopo", "Panel", &mut problems) },
            btnVoltar: Button { id: handles::resolve(ui, root, "btnVoltar", "Button", &mut problems) },
            cbCamera: ComboBox { id: handles::resolve(ui, root, "cbCamera", "ComboBox", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            layTrecho: Layout { id: handles::resolve(ui, root, "layTrecho", "Layout", &mut problems) },
            lblInicio: Label { id: handles::resolve(ui, root, "lblInicio", "Label", &mut problems) },
            dtInicio: DateTimeEdit { id: handles::resolve(ui, root, "dtInicio", "DateTimeEdit", &mut problems) },
            segPeriodo: SegmentedControl { id: handles::resolve(ui, root, "segPeriodo", "SegmentedControl", &mut problems) },
            btnAnalisar: Button { id: handles::resolve(ui, root, "btnAnalisar", "Button", &mut problems) },
            sbAjuste: ScrollBox { id: handles::resolve(ui, root, "sbAjuste", "ScrollBox", &mut problems) },
            laySens: Layout { id: handles::resolve(ui, root, "laySens", "Layout", &mut problems) },
            lblSensValor: Label { id: handles::resolve(ui, root, "lblSensValor", "Label", &mut problems) },
            lblSens: Label { id: handles::resolve(ui, root, "lblSens", "Label", &mut problems) },
            tbLimiar: TrackBar { id: handles::resolve(ui, root, "tbLimiar", "TrackBar", &mut problems) },
            layEscala: Layout { id: handles::resolve(ui, root, "layEscala", "Layout", &mut problems) },
            lblPegaMais: Label { id: handles::resolve(ui, root, "lblPegaMais", "Label", &mut problems) },
            lblPegaMenos: Label { id: handles::resolve(ui, root, "lblPegaMenos", "Label", &mut problems) },
            lblResumo: Label { id: handles::resolve(ui, root, "lblResumo", "Label", &mut problems) },
            layCena: Layout { id: handles::resolve(ui, root, "layCena", "Layout", &mut problems) },
            lblCenaValor: Label { id: handles::resolve(ui, root, "lblCenaValor", "Label", &mut problems) },
            lblCena: Label { id: handles::resolve(ui, root, "lblCena", "Label", &mut problems) },
            tbCena: TrackBar { id: handles::resolve(ui, root, "tbCena", "TrackBar", &mut problems) },
            lblCenaAjuda: Label { id: handles::resolve(ui, root, "lblCenaAjuda", "Label", &mut problems) },
            layDelta: Layout { id: handles::resolve(ui, root, "layDelta", "Layout", &mut problems) },
            lblDeltaValor: Label { id: handles::resolve(ui, root, "lblDeltaValor", "Label", &mut problems) },
            lblDelta: Label { id: handles::resolve(ui, root, "lblDelta", "Label", &mut problems) },
            tbDelta: TrackBar { id: handles::resolve(ui, root, "tbDelta", "TrackBar", &mut problems) },
            lblDeltaAjuda: Label { id: handles::resolve(ui, root, "lblDeltaAjuda", "Label", &mut problems) },
            layGrade: Layout { id: handles::resolve(ui, root, "layGrade", "Layout", &mut problems) },
            segGrade: SegmentedControl { id: handles::resolve(ui, root, "segGrade", "SegmentedControl", &mut problems) },
            lblGrade: Label { id: handles::resolve(ui, root, "lblGrade", "Label", &mut problems) },
            layPasso: Layout { id: handles::resolve(ui, root, "layPasso", "Layout", &mut problems) },
            segPasso: SegmentedControl { id: handles::resolve(ui, root, "segPasso", "SegmentedControl", &mut problems) },
            lblPasso: Label { id: handles::resolve(ui, root, "lblPasso", "Label", &mut problems) },
            lblRefazer: Label { id: handles::resolve(ui, root, "lblRefazer", "Label", &mut problems) },
            layAcoes: Layout { id: handles::resolve(ui, root, "layAcoes", "Layout", &mut problems) },
            btnAplicar: Button { id: handles::resolve(ui, root, "btnAplicar", "Button", &mut problems) },
            lblMsg: Label { id: handles::resolve(ui, root, "lblMsg", "Label", &mut problems) },
            pnlCurva: Panel { id: handles::resolve(ui, root, "pnlCurva", "Panel", &mut problems) },
            pnlQuadro: Panel { id: handles::resolve(ui, root, "pnlQuadro", "Panel", &mut problems) },
            imgQuadro: Image { id: handles::resolve(ui, root, "imgQuadro", "Image", &mut problems) },
            pnlCaixa: Panel { id: handles::resolve(ui, root, "pnlCaixa", "Panel", &mut problems) },
            pnlSelo: Panel { id: handles::resolve(ui, root, "pnlSelo", "Panel", &mut problems) },
            lblSelo: Label { id: handles::resolve(ui, root, "lblSelo", "Label", &mut problems) },
            layZonas: Layout { id: handles::resolve(ui, root, "layZonas", "Layout", &mut problems) },
            btnZonas: Button { id: handles::resolve(ui, root, "btnZonas", "Button", &mut problems) },
            btnLimparZonas: Button { id: handles::resolve(ui, root, "btnLimparZonas", "Button", &mut problems) },
            lblZonas: Label { id: handles::resolve(ui, root, "lblZonas", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraDeteccao não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraDeteccaoComponents {
            form: instance.form,
            pnlTopo: instance.pnlTopo,
            btnVoltar: instance.btnVoltar,
            cbCamera: instance.cbCamera,
            lblTitulo: instance.lblTitulo,
            layTrecho: instance.layTrecho,
            lblInicio: instance.lblInicio,
            dtInicio: instance.dtInicio,
            segPeriodo: instance.segPeriodo,
            btnAnalisar: instance.btnAnalisar,
            sbAjuste: instance.sbAjuste,
            laySens: instance.laySens,
            lblSensValor: instance.lblSensValor,
            lblSens: instance.lblSens,
            tbLimiar: instance.tbLimiar,
            layEscala: instance.layEscala,
            lblPegaMais: instance.lblPegaMais,
            lblPegaMenos: instance.lblPegaMenos,
            lblResumo: instance.lblResumo,
            layCena: instance.layCena,
            lblCenaValor: instance.lblCenaValor,
            lblCena: instance.lblCena,
            tbCena: instance.tbCena,
            lblCenaAjuda: instance.lblCenaAjuda,
            layDelta: instance.layDelta,
            lblDeltaValor: instance.lblDeltaValor,
            lblDelta: instance.lblDelta,
            tbDelta: instance.tbDelta,
            lblDeltaAjuda: instance.lblDeltaAjuda,
            layGrade: instance.layGrade,
            segGrade: instance.segGrade,
            lblGrade: instance.lblGrade,
            layPasso: instance.layPasso,
            segPasso: instance.segPasso,
            lblPasso: instance.lblPasso,
            lblRefazer: instance.lblRefazer,
            layAcoes: instance.layAcoes,
            btnAplicar: instance.btnAplicar,
            lblMsg: instance.lblMsg,
            pnlCurva: instance.pnlCurva,
            pnlQuadro: instance.pnlQuadro,
            imgQuadro: instance.imgQuadro,
            pnlCaixa: instance.pnlCaixa,
            pnlSelo: instance.pnlSelo,
            lblSelo: instance.lblSelo,
            layZonas: instance.layZonas,
            btnZonas: instance.btnZonas,
            btnLimparZonas: instance.btnLimparZonas,
            lblZonas: instance.lblZonas,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraDeteccao aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraDeteccao chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraDeteccaoComponents> {
        ui.form_components(ui.find_path("fraDeteccao")?)
    }

    /// Cria o fraDeteccao (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraDeteccao")
    }

    /// Cria mais um fraDeteccao dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraDeteccao`, `fraDeteccao2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraDeteccaoComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraDeteccao")?;
        let name = ui.free_name_in(parent, "fraDeteccao");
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

    /// Os componentes de uma instância do fraDeteccao (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraDeteccaoComponents> {
        ui.form_components(root)
    }

    /// O fraDeteccao aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraDeteccao, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraDeteccao> {
        ui.form_instance(ui.find_path("fraDeteccao")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraDeteccao> {
        let form = ui.find_path("fraDeteccao")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnVoltar" => Some(self.btnVoltar),
            "btnAnalisar" => Some(self.btnAnalisar),
            "btnAplicar" => Some(self.btnAplicar),
            "btnZonas" => Some(self.btnZonas),
            "btnLimparZonas" => Some(self.btnLimparZonas),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cbCamera" => Some(self.cbCamera),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O DateTimeEdit deste form com o nome (`None` se não há um DateTimeEdit com ele).
    pub fn find_date_time_edit(&self, name: &str) -> Option<DateTimeEdit> {
        match name {
            "dtInicio" => Some(self.dtInicio),
            _ => None,
        }
    }

    /// O DateTimeEdit que disparou o evento (`None` se o `sender` não é um DateTimeEdit deste form).
    pub fn sender_as_date_time_edit(&self, ui: &Ui, sender: ComponentId) -> Option<DateTimeEdit> {
        self.find_date_time_edit(ui.name(sender)?)
    }

    /// O Image deste form com o nome (`None` se não há um Image com ele).
    pub fn find_image(&self, name: &str) -> Option<Image> {
        match name {
            "imgQuadro" => Some(self.imgQuadro),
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
            "lblTitulo" => Some(self.lblTitulo),
            "lblInicio" => Some(self.lblInicio),
            "lblSensValor" => Some(self.lblSensValor),
            "lblSens" => Some(self.lblSens),
            "lblPegaMais" => Some(self.lblPegaMais),
            "lblPegaMenos" => Some(self.lblPegaMenos),
            "lblResumo" => Some(self.lblResumo),
            "lblCenaValor" => Some(self.lblCenaValor),
            "lblCena" => Some(self.lblCena),
            "lblCenaAjuda" => Some(self.lblCenaAjuda),
            "lblDeltaValor" => Some(self.lblDeltaValor),
            "lblDelta" => Some(self.lblDelta),
            "lblDeltaAjuda" => Some(self.lblDeltaAjuda),
            "lblGrade" => Some(self.lblGrade),
            "lblPasso" => Some(self.lblPasso),
            "lblRefazer" => Some(self.lblRefazer),
            "lblMsg" => Some(self.lblMsg),
            "lblSelo" => Some(self.lblSelo),
            "lblZonas" => Some(self.lblZonas),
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
            "layTrecho" => Some(self.layTrecho),
            "laySens" => Some(self.laySens),
            "layEscala" => Some(self.layEscala),
            "layCena" => Some(self.layCena),
            "layDelta" => Some(self.layDelta),
            "layGrade" => Some(self.layGrade),
            "layPasso" => Some(self.layPasso),
            "layAcoes" => Some(self.layAcoes),
            "layZonas" => Some(self.layZonas),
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
            "pnlTopo" => Some(self.pnlTopo),
            "pnlCurva" => Some(self.pnlCurva),
            "pnlQuadro" => Some(self.pnlQuadro),
            "pnlCaixa" => Some(self.pnlCaixa),
            "pnlSelo" => Some(self.pnlSelo),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "sbAjuste" => Some(self.sbAjuste),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }

    /// O SegmentedControl deste form com o nome (`None` se não há um SegmentedControl com ele).
    pub fn find_segmented_control(&self, name: &str) -> Option<SegmentedControl> {
        match name {
            "segPeriodo" => Some(self.segPeriodo),
            "segGrade" => Some(self.segGrade),
            "segPasso" => Some(self.segPasso),
            _ => None,
        }
    }

    /// O SegmentedControl que disparou o evento (`None` se o `sender` não é um SegmentedControl deste form).
    pub fn sender_as_segmented_control(&self, ui: &Ui, sender: ComponentId) -> Option<SegmentedControl> {
        self.find_segmented_control(ui.name(sender)?)
    }

    /// O TrackBar deste form com o nome (`None` se não há um TrackBar com ele).
    pub fn find_track_bar(&self, name: &str) -> Option<TrackBar> {
        match name {
            "tbLimiar" => Some(self.tbLimiar),
            "tbCena" => Some(self.tbCena),
            "tbDelta" => Some(self.tbDelta),
            _ => None,
        }
    }

    /// O TrackBar que disparou o evento (`None` se o `sender` não é um TrackBar deste form).
    pub fn sender_as_track_bar(&self, ui: &Ui, sender: ComponentId) -> Option<TrackBar> {
        self.find_track_bar(ui.name(sender)?)
    }
}
