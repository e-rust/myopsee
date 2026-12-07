
/// O form fraCamerasServ: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraCamerasServ {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub btnNova: Button,
    pub lblTitulo: Label,
    pub lblVazio: Label,
    pub drCams: DataRepeater,
    pub linCam: Layout,
    pub crdCam: Panel,
    pub layPinCam: Layout,
    pub pinCam: Panel,
    pub layTextoCam: Layout,
    pub lblNomeCam: Label,
    pub lblUrlCam: Label,
    pub cdsCams: ClientDataSet,
    pub fldCamNome: Field,
    pub dsCams: DataSource,
    pub data: super::fracamerasserv::Data,
}

/// Os componentes do fraCamerasServ sem o estado, para o código fora dos handlers
/// (`FraCamerasServ::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraCamerasServComponents {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub btnNova: Button,
    pub lblTitulo: Label,
    pub lblVazio: Label,
    pub drCams: DataRepeater,
    pub linCam: Layout,
    pub crdCam: Panel,
    pub layPinCam: Layout,
    pub pinCam: Panel,
    pub layTextoCam: Layout,
    pub lblNomeCam: Label,
    pub lblUrlCam: Label,
    pub cdsCams: ClientDataSet,
    pub fldCamNome: Field,
    pub dsCams: DataSource,
}

/// Uma linha do `drCams` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FraCamerasServDrCamsRow {
    pub index: usize,
    pub linCam: Layout,
    pub crdCam: Panel,
    pub layPinCam: Layout,
    pub pinCam: Panel,
    pub layTextoCam: Layout,
    pub lblNomeCam: Label,
    pub lblUrlCam: Label,
}

impl FraCamerasServComponents {
    /// A linha do item `index` do `drCams` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drCams_row(&self, ui: &Ui, index: usize) -> Option<FraCamerasServDrCamsRow> {
        Some(FraCamerasServDrCamsRow {
            index,
            linCam: Layout { id: aylis::prelude::VirtualList::part(ui, self.drCams.id, index, self.linCam.id)? },
            crdCam: Panel { id: aylis::prelude::VirtualList::part(ui, self.drCams.id, index, self.crdCam.id)? },
            layPinCam: Layout { id: aylis::prelude::VirtualList::part(ui, self.drCams.id, index, self.layPinCam.id)? },
            pinCam: Panel { id: aylis::prelude::VirtualList::part(ui, self.drCams.id, index, self.pinCam.id)? },
            layTextoCam: Layout { id: aylis::prelude::VirtualList::part(ui, self.drCams.id, index, self.layTextoCam.id)? },
            lblNomeCam: Label { id: aylis::prelude::VirtualList::part(ui, self.drCams.id, index, self.lblNomeCam.id)? },
            lblUrlCam: Label { id: aylis::prelude::VirtualList::part(ui, self.drCams.id, index, self.lblUrlCam.id)? },
        })
    }

    /// A linha do `drCams` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drCams_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraCamerasServDrCamsRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drCams.id, component)?;
        self.drCams_row(ui, index)
    }

}

impl std::ops::Deref for FraCamerasServ {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraCamerasServ {
    /// A linha do item `index` do `drCams` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drCams_row(&self, ui: &Ui, index: usize) -> Option<FraCamerasServDrCamsRow> {
        Some(FraCamerasServDrCamsRow {
            index,
            linCam: Layout { id: aylis::prelude::VirtualList::part(ui, self.drCams.id, index, self.linCam.id)? },
            crdCam: Panel { id: aylis::prelude::VirtualList::part(ui, self.drCams.id, index, self.crdCam.id)? },
            layPinCam: Layout { id: aylis::prelude::VirtualList::part(ui, self.drCams.id, index, self.layPinCam.id)? },
            pinCam: Panel { id: aylis::prelude::VirtualList::part(ui, self.drCams.id, index, self.pinCam.id)? },
            layTextoCam: Layout { id: aylis::prelude::VirtualList::part(ui, self.drCams.id, index, self.layTextoCam.id)? },
            lblNomeCam: Label { id: aylis::prelude::VirtualList::part(ui, self.drCams.id, index, self.lblNomeCam.id)? },
            lblUrlCam: Label { id: aylis::prelude::VirtualList::part(ui, self.drCams.id, index, self.lblUrlCam.id)? },
        })
    }

    /// A linha do `drCams` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drCams_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraCamerasServDrCamsRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drCams.id, component)?;
        self.drCams_row(ui, index)
    }

    /// Monta a instância de um fraCamerasServ recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlTopo: Panel { id: handles::resolve(ui, root, "pnlTopo", "Panel", &mut problems) },
            btnVoltar: Button { id: handles::resolve(ui, root, "btnVoltar", "Button", &mut problems) },
            btnNova: Button { id: handles::resolve(ui, root, "btnNova", "Button", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lblVazio: Label { id: handles::resolve(ui, root, "lblVazio", "Label", &mut problems) },
            drCams: DataRepeater { id: handles::resolve(ui, root, "drCams", "DataRepeater", &mut problems) },
            linCam: Layout { id: handles::resolve(ui, root, "linCam", "Layout", &mut problems) },
            crdCam: Panel { id: handles::resolve(ui, root, "crdCam", "Panel", &mut problems) },
            layPinCam: Layout { id: handles::resolve(ui, root, "layPinCam", "Layout", &mut problems) },
            pinCam: Panel { id: handles::resolve(ui, root, "pinCam", "Panel", &mut problems) },
            layTextoCam: Layout { id: handles::resolve(ui, root, "layTextoCam", "Layout", &mut problems) },
            lblNomeCam: Label { id: handles::resolve(ui, root, "lblNomeCam", "Label", &mut problems) },
            lblUrlCam: Label { id: handles::resolve(ui, root, "lblUrlCam", "Label", &mut problems) },
            cdsCams: ClientDataSet { id: handles::resolve(ui, root, "cdsCams", "ClientDataSet", &mut problems) },
            fldCamNome: Field { id: handles::resolve(ui, root, "fldCamNome", "Field", &mut problems) },
            dsCams: DataSource { id: handles::resolve(ui, root, "dsCams", "DataSource", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraCamerasServ não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraCamerasServComponents {
            form: instance.form,
            pnlTopo: instance.pnlTopo,
            btnVoltar: instance.btnVoltar,
            btnNova: instance.btnNova,
            lblTitulo: instance.lblTitulo,
            lblVazio: instance.lblVazio,
            drCams: instance.drCams,
            linCam: instance.linCam,
            crdCam: instance.crdCam,
            layPinCam: instance.layPinCam,
            pinCam: instance.pinCam,
            layTextoCam: instance.layTextoCam,
            lblNomeCam: instance.lblNomeCam,
            lblUrlCam: instance.lblUrlCam,
            cdsCams: instance.cdsCams,
            fldCamNome: instance.fldCamNome,
            dsCams: instance.dsCams,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraCamerasServ aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraCamerasServ chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraCamerasServComponents> {
        ui.form_components(ui.find_path("fraCamerasServ")?)
    }

    /// Cria o fraCamerasServ (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraCamerasServ")
    }

    /// Cria mais um fraCamerasServ dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraCamerasServ`, `fraCamerasServ2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraCamerasServComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraCamerasServ")?;
        let name = ui.free_name_in(parent, "fraCamerasServ");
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

    /// Os componentes de uma instância do fraCamerasServ (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraCamerasServComponents> {
        ui.form_components(root)
    }

    /// O fraCamerasServ aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraCamerasServ, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraCamerasServ> {
        ui.form_instance(ui.find_path("fraCamerasServ")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraCamerasServ> {
        let form = ui.find_path("fraCamerasServ")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnVoltar" => Some(self.btnVoltar),
            "btnNova" => Some(self.btnNova),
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
            "cdsCams" => Some(self.cdsCams),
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
            "drCams" => Some(self.drCams),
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
            "dsCams" => Some(self.dsCams),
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
            "fldCamNome" => Some(self.fldCamNome),
            _ => None,
        }
    }

    /// O Field que disparou o evento (`None` se o `sender` não é um Field deste form).
    pub fn sender_as_field(&self, ui: &Ui, sender: ComponentId) -> Option<Field> {
        self.find_field(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTitulo" => Some(self.lblTitulo),
            "lblVazio" => Some(self.lblVazio),
            "lblNomeCam" => Some(self.lblNomeCam),
            "lblUrlCam" => Some(self.lblUrlCam),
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
            "linCam" => Some(self.linCam),
            "layPinCam" => Some(self.layPinCam),
            "layTextoCam" => Some(self.layTextoCam),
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
            "crdCam" => Some(self.crdCam),
            "pinCam" => Some(self.pinCam),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
