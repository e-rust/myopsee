
/// O form fraEventos: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraEventos {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub lblConta: Label,
    pub segFiltro: SegmentedControl,
    pub lblTitulo: Label,
    pub lblVazio: Label,
    pub drEventos: DataRepeater,
    pub linEv: Layout,
    pub crdEv: Panel,
    pub layRodapeEv: Layout,
    pub layPinEv: Layout,
    pub pinEv: Panel,
    pub lblHora: Label,
    pub lblNome: Label,
    pub imgEv: Image,
    pub cdsEventos: ClientDataSet,
    pub fldEvHora: Field,
    pub dsEventos: DataSource,
    pub data: super::fraeventos::Data,
}

/// Os componentes do fraEventos sem o estado, para o código fora dos handlers
/// (`FraEventos::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraEventosComponents {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub lblConta: Label,
    pub segFiltro: SegmentedControl,
    pub lblTitulo: Label,
    pub lblVazio: Label,
    pub drEventos: DataRepeater,
    pub linEv: Layout,
    pub crdEv: Panel,
    pub layRodapeEv: Layout,
    pub layPinEv: Layout,
    pub pinEv: Panel,
    pub lblHora: Label,
    pub lblNome: Label,
    pub imgEv: Image,
    pub cdsEventos: ClientDataSet,
    pub fldEvHora: Field,
    pub dsEventos: DataSource,
}

/// Uma linha do `drEventos` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FraEventosDrEventosRow {
    pub index: usize,
    pub linEv: Layout,
    pub crdEv: Panel,
    pub layRodapeEv: Layout,
    pub layPinEv: Layout,
    pub pinEv: Panel,
    pub lblHora: Label,
    pub lblNome: Label,
    pub imgEv: Image,
}

impl FraEventosComponents {
    /// A linha do item `index` do `drEventos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drEventos_row(&self, ui: &Ui, index: usize) -> Option<FraEventosDrEventosRow> {
        Some(FraEventosDrEventosRow {
            index,
            linEv: Layout { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.linEv.id)? },
            crdEv: Panel { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.crdEv.id)? },
            layRodapeEv: Layout { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.layRodapeEv.id)? },
            layPinEv: Layout { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.layPinEv.id)? },
            pinEv: Panel { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.pinEv.id)? },
            lblHora: Label { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.lblHora.id)? },
            lblNome: Label { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.lblNome.id)? },
            imgEv: Image { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.imgEv.id)? },
        })
    }

    /// A linha do `drEventos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drEventos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraEventosDrEventosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drEventos.id, component)?;
        self.drEventos_row(ui, index)
    }

}

impl std::ops::Deref for FraEventos {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraEventos {
    /// A linha do item `index` do `drEventos` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drEventos_row(&self, ui: &Ui, index: usize) -> Option<FraEventosDrEventosRow> {
        Some(FraEventosDrEventosRow {
            index,
            linEv: Layout { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.linEv.id)? },
            crdEv: Panel { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.crdEv.id)? },
            layRodapeEv: Layout { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.layRodapeEv.id)? },
            layPinEv: Layout { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.layPinEv.id)? },
            pinEv: Panel { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.pinEv.id)? },
            lblHora: Label { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.lblHora.id)? },
            lblNome: Label { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.lblNome.id)? },
            imgEv: Image { id: aylis::prelude::VirtualList::part(ui, self.drEventos.id, index, self.imgEv.id)? },
        })
    }

    /// A linha do `drEventos` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drEventos_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraEventosDrEventosRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drEventos.id, component)?;
        self.drEventos_row(ui, index)
    }

    /// Monta a instância de um fraEventos recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlTopo: Panel { id: handles::resolve(ui, root, "pnlTopo", "Panel", &mut problems) },
            btnVoltar: Button { id: handles::resolve(ui, root, "btnVoltar", "Button", &mut problems) },
            lblConta: Label { id: handles::resolve(ui, root, "lblConta", "Label", &mut problems) },
            segFiltro: SegmentedControl { id: handles::resolve(ui, root, "segFiltro", "SegmentedControl", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lblVazio: Label { id: handles::resolve(ui, root, "lblVazio", "Label", &mut problems) },
            drEventos: DataRepeater { id: handles::resolve(ui, root, "drEventos", "DataRepeater", &mut problems) },
            linEv: Layout { id: handles::resolve(ui, root, "linEv", "Layout", &mut problems) },
            crdEv: Panel { id: handles::resolve(ui, root, "crdEv", "Panel", &mut problems) },
            layRodapeEv: Layout { id: handles::resolve(ui, root, "layRodapeEv", "Layout", &mut problems) },
            layPinEv: Layout { id: handles::resolve(ui, root, "layPinEv", "Layout", &mut problems) },
            pinEv: Panel { id: handles::resolve(ui, root, "pinEv", "Panel", &mut problems) },
            lblHora: Label { id: handles::resolve(ui, root, "lblHora", "Label", &mut problems) },
            lblNome: Label { id: handles::resolve(ui, root, "lblNome", "Label", &mut problems) },
            imgEv: Image { id: handles::resolve(ui, root, "imgEv", "Image", &mut problems) },
            cdsEventos: ClientDataSet { id: handles::resolve(ui, root, "cdsEventos", "ClientDataSet", &mut problems) },
            fldEvHora: Field { id: handles::resolve(ui, root, "fldEvHora", "Field", &mut problems) },
            dsEventos: DataSource { id: handles::resolve(ui, root, "dsEventos", "DataSource", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraEventos não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraEventosComponents {
            form: instance.form,
            pnlTopo: instance.pnlTopo,
            btnVoltar: instance.btnVoltar,
            lblConta: instance.lblConta,
            segFiltro: instance.segFiltro,
            lblTitulo: instance.lblTitulo,
            lblVazio: instance.lblVazio,
            drEventos: instance.drEventos,
            linEv: instance.linEv,
            crdEv: instance.crdEv,
            layRodapeEv: instance.layRodapeEv,
            layPinEv: instance.layPinEv,
            pinEv: instance.pinEv,
            lblHora: instance.lblHora,
            lblNome: instance.lblNome,
            imgEv: instance.imgEv,
            cdsEventos: instance.cdsEventos,
            fldEvHora: instance.fldEvHora,
            dsEventos: instance.dsEventos,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraEventos aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraEventos chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraEventosComponents> {
        ui.form_components(ui.find_path("fraEventos")?)
    }

    /// Cria o fraEventos (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraEventos")
    }

    /// Cria mais um fraEventos dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraEventos`, `fraEventos2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraEventosComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraEventos")?;
        let name = ui.free_name_in(parent, "fraEventos");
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

    /// Os componentes de uma instância do fraEventos (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraEventosComponents> {
        ui.form_components(root)
    }

    /// O fraEventos aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraEventos, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraEventos> {
        ui.form_instance(ui.find_path("fraEventos")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraEventos> {
        let form = ui.find_path("fraEventos")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnVoltar" => Some(self.btnVoltar),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O ClientDataSet deste form com o nome (`None` se não há um ClientDataSet com ele).
    pub fn find_client_data_set(&self, name: &str) -> Option<ClientDataSet> {
        match name {
            "cdsEventos" => Some(self.cdsEventos),
            _ => None,
        }
    }

    /// O ClientDataSet que disparou o evento (`None` se o `sender` não é um ClientDataSet deste form).
    pub fn sender_as_client_data_set(&self, ui: &Ui, sender: ComponentId) -> Option<ClientDataSet> {
        self.find_client_data_set(ui.name(sender)?)
    }

    /// O DataRepeater deste form com o nome (`None` se não há um DataRepeater com ele).
    pub fn find_data_repeater(&self, name: &str) -> Option<DataRepeater> {
        match name {
            "drEventos" => Some(self.drEventos),
            _ => None,
        }
    }

    /// O DataRepeater que disparou o evento (`None` se o `sender` não é um DataRepeater deste form).
    pub fn sender_as_data_repeater(&self, ui: &Ui, sender: ComponentId) -> Option<DataRepeater> {
        self.find_data_repeater(ui.name(sender)?)
    }

    /// O DataSource deste form com o nome (`None` se não há um DataSource com ele).
    pub fn find_data_source(&self, name: &str) -> Option<DataSource> {
        match name {
            "dsEventos" => Some(self.dsEventos),
            _ => None,
        }
    }

    /// O DataSource que disparou o evento (`None` se o `sender` não é um DataSource deste form).
    pub fn sender_as_data_source(&self, ui: &Ui, sender: ComponentId) -> Option<DataSource> {
        self.find_data_source(ui.name(sender)?)
    }

    /// O Field deste form com o nome (`None` se não há um Field com ele).
    pub fn find_field(&self, name: &str) -> Option<Field> {
        match name {
            "fldEvHora" => Some(self.fldEvHora),
            _ => None,
        }
    }

    /// O Field que disparou o evento (`None` se o `sender` não é um Field deste form).
    pub fn sender_as_field(&self, ui: &Ui, sender: ComponentId) -> Option<Field> {
        self.find_field(ui.name(sender)?)
    }

    /// O Image deste form com o nome (`None` se não há um Image com ele).
    pub fn find_image(&self, name: &str) -> Option<Image> {
        match name {
            "imgEv" => Some(self.imgEv),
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
            "lblConta" => Some(self.lblConta),
            "lblTitulo" => Some(self.lblTitulo),
            "lblVazio" => Some(self.lblVazio),
            "lblHora" => Some(self.lblHora),
            "lblNome" => Some(self.lblNome),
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
            "linEv" => Some(self.linEv),
            "layRodapeEv" => Some(self.layRodapeEv),
            "layPinEv" => Some(self.layPinEv),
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
            "crdEv" => Some(self.crdEv),
            "pinEv" => Some(self.pinEv),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O SegmentedControl deste form com o nome (`None` se não há um SegmentedControl com ele).
    pub fn find_segmented_control(&self, name: &str) -> Option<SegmentedControl> {
        match name {
            "segFiltro" => Some(self.segFiltro),
            _ => None,
        }
    }

    /// O SegmentedControl que disparou o evento (`None` se o `sender` não é um SegmentedControl deste form).
    pub fn sender_as_segmented_control(&self, ui: &Ui, sender: ComponentId) -> Option<SegmentedControl> {
        self.find_segmented_control(ui.name(sender)?)
    }
}
