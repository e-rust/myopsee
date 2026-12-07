
/// O form fraCameraServ: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraCameraServ {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub btnSalvar: Button,
    pub lblTitulo: Label,
    pub sbForm: ScrollBox,
    pub lblAviso: Label,
    pub edtNome: Edit,
    pub lblNomeAjuda: Label,
    pub swAtiva: Switch,
    pub swAudio: Switch,
    pub edtPtz: Edit,
    pub layProcurar: Layout,
    pub btnProcurar: Button,
    pub lblPtzAjuda: Label,
    pub lblCaminhos: Label,
    pub lblCaminhosAjuda: Label,
    pub drRotas: DataRepeater,
    pub pnlRota: Panel,
    pub layRotaTopo: Layout,
    pub btnRemoverRota: Button,
    pub lblRotaTitulo: Label,
    pub edtRotaUrl: Edit,
    pub edtRotaUsuario: Edit,
    pub edtRotaSenha: Edit,
    pub edtRotaTransporte: Edit,
    pub lblRotaAjuda: Label,
    pub layNovaRota: Layout,
    pub btnNovaRota: Button,
    pub lblMsg: Label,
    pub cdsRotas: ClientDataSet,
    pub fldRotaUrl: Field,
    pub dsRotas: DataSource,
    pub data: super::fracameraserv::Data,
}

/// Os componentes do fraCameraServ sem o estado, para o código fora dos handlers
/// (`FraCameraServ::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraCameraServComponents {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub btnSalvar: Button,
    pub lblTitulo: Label,
    pub sbForm: ScrollBox,
    pub lblAviso: Label,
    pub edtNome: Edit,
    pub lblNomeAjuda: Label,
    pub swAtiva: Switch,
    pub swAudio: Switch,
    pub edtPtz: Edit,
    pub layProcurar: Layout,
    pub btnProcurar: Button,
    pub lblPtzAjuda: Label,
    pub lblCaminhos: Label,
    pub lblCaminhosAjuda: Label,
    pub drRotas: DataRepeater,
    pub pnlRota: Panel,
    pub layRotaTopo: Layout,
    pub btnRemoverRota: Button,
    pub lblRotaTitulo: Label,
    pub edtRotaUrl: Edit,
    pub edtRotaUsuario: Edit,
    pub edtRotaSenha: Edit,
    pub edtRotaTransporte: Edit,
    pub lblRotaAjuda: Label,
    pub layNovaRota: Layout,
    pub btnNovaRota: Button,
    pub lblMsg: Label,
    pub cdsRotas: ClientDataSet,
    pub fldRotaUrl: Field,
    pub dsRotas: DataSource,
}

/// Uma linha do `drRotas` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FraCameraServDrRotasRow {
    pub index: usize,
    pub pnlRota: Panel,
    pub layRotaTopo: Layout,
    pub btnRemoverRota: Button,
    pub lblRotaTitulo: Label,
    pub edtRotaUrl: Edit,
    pub edtRotaUsuario: Edit,
    pub edtRotaSenha: Edit,
    pub edtRotaTransporte: Edit,
    pub lblRotaAjuda: Label,
}

impl FraCameraServComponents {
    /// A linha do item `index` do `drRotas` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drRotas_row(&self, ui: &Ui, index: usize) -> Option<FraCameraServDrRotasRow> {
        Some(FraCameraServDrRotasRow {
            index,
            pnlRota: Panel { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.pnlRota.id)? },
            layRotaTopo: Layout { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.layRotaTopo.id)? },
            btnRemoverRota: Button { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.btnRemoverRota.id)? },
            lblRotaTitulo: Label { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.lblRotaTitulo.id)? },
            edtRotaUrl: Edit { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.edtRotaUrl.id)? },
            edtRotaUsuario: Edit { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.edtRotaUsuario.id)? },
            edtRotaSenha: Edit { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.edtRotaSenha.id)? },
            edtRotaTransporte: Edit { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.edtRotaTransporte.id)? },
            lblRotaAjuda: Label { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.lblRotaAjuda.id)? },
        })
    }

    /// A linha do `drRotas` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drRotas_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraCameraServDrRotasRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drRotas.id, component)?;
        self.drRotas_row(ui, index)
    }

}

impl std::ops::Deref for FraCameraServ {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraCameraServ {
    /// A linha do item `index` do `drRotas` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drRotas_row(&self, ui: &Ui, index: usize) -> Option<FraCameraServDrRotasRow> {
        Some(FraCameraServDrRotasRow {
            index,
            pnlRota: Panel { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.pnlRota.id)? },
            layRotaTopo: Layout { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.layRotaTopo.id)? },
            btnRemoverRota: Button { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.btnRemoverRota.id)? },
            lblRotaTitulo: Label { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.lblRotaTitulo.id)? },
            edtRotaUrl: Edit { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.edtRotaUrl.id)? },
            edtRotaUsuario: Edit { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.edtRotaUsuario.id)? },
            edtRotaSenha: Edit { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.edtRotaSenha.id)? },
            edtRotaTransporte: Edit { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.edtRotaTransporte.id)? },
            lblRotaAjuda: Label { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.lblRotaAjuda.id)? },
        })
    }

    /// A linha do `drRotas` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drRotas_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraCameraServDrRotasRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drRotas.id, component)?;
        self.drRotas_row(ui, index)
    }

    /// Monta a instância de um fraCameraServ recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlTopo: Panel { id: handles::resolve(ui, root, "pnlTopo", "Panel", &mut problems) },
            btnVoltar: Button { id: handles::resolve(ui, root, "btnVoltar", "Button", &mut problems) },
            btnSalvar: Button { id: handles::resolve(ui, root, "btnSalvar", "Button", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            sbForm: ScrollBox { id: handles::resolve(ui, root, "sbForm", "ScrollBox", &mut problems) },
            lblAviso: Label { id: handles::resolve(ui, root, "lblAviso", "Label", &mut problems) },
            edtNome: Edit { id: handles::resolve(ui, root, "edtNome", "Edit", &mut problems) },
            lblNomeAjuda: Label { id: handles::resolve(ui, root, "lblNomeAjuda", "Label", &mut problems) },
            swAtiva: Switch { id: handles::resolve(ui, root, "swAtiva", "Switch", &mut problems) },
            swAudio: Switch { id: handles::resolve(ui, root, "swAudio", "Switch", &mut problems) },
            edtPtz: Edit { id: handles::resolve(ui, root, "edtPtz", "Edit", &mut problems) },
            layProcurar: Layout { id: handles::resolve(ui, root, "layProcurar", "Layout", &mut problems) },
            btnProcurar: Button { id: handles::resolve(ui, root, "btnProcurar", "Button", &mut problems) },
            lblPtzAjuda: Label { id: handles::resolve(ui, root, "lblPtzAjuda", "Label", &mut problems) },
            lblCaminhos: Label { id: handles::resolve(ui, root, "lblCaminhos", "Label", &mut problems) },
            lblCaminhosAjuda: Label { id: handles::resolve(ui, root, "lblCaminhosAjuda", "Label", &mut problems) },
            drRotas: DataRepeater { id: handles::resolve(ui, root, "drRotas", "DataRepeater", &mut problems) },
            pnlRota: Panel { id: handles::resolve(ui, root, "pnlRota", "Panel", &mut problems) },
            layRotaTopo: Layout { id: handles::resolve(ui, root, "layRotaTopo", "Layout", &mut problems) },
            btnRemoverRota: Button { id: handles::resolve(ui, root, "btnRemoverRota", "Button", &mut problems) },
            lblRotaTitulo: Label { id: handles::resolve(ui, root, "lblRotaTitulo", "Label", &mut problems) },
            edtRotaUrl: Edit { id: handles::resolve(ui, root, "edtRotaUrl", "Edit", &mut problems) },
            edtRotaUsuario: Edit { id: handles::resolve(ui, root, "edtRotaUsuario", "Edit", &mut problems) },
            edtRotaSenha: Edit { id: handles::resolve(ui, root, "edtRotaSenha", "Edit", &mut problems) },
            edtRotaTransporte: Edit { id: handles::resolve(ui, root, "edtRotaTransporte", "Edit", &mut problems) },
            lblRotaAjuda: Label { id: handles::resolve(ui, root, "lblRotaAjuda", "Label", &mut problems) },
            layNovaRota: Layout { id: handles::resolve(ui, root, "layNovaRota", "Layout", &mut problems) },
            btnNovaRota: Button { id: handles::resolve(ui, root, "btnNovaRota", "Button", &mut problems) },
            lblMsg: Label { id: handles::resolve(ui, root, "lblMsg", "Label", &mut problems) },
            cdsRotas: ClientDataSet { id: handles::resolve(ui, root, "cdsRotas", "ClientDataSet", &mut problems) },
            fldRotaUrl: Field { id: handles::resolve(ui, root, "fldRotaUrl", "Field", &mut problems) },
            dsRotas: DataSource { id: handles::resolve(ui, root, "dsRotas", "DataSource", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraCameraServ não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraCameraServComponents {
            form: instance.form,
            pnlTopo: instance.pnlTopo,
            btnVoltar: instance.btnVoltar,
            btnSalvar: instance.btnSalvar,
            lblTitulo: instance.lblTitulo,
            sbForm: instance.sbForm,
            lblAviso: instance.lblAviso,
            edtNome: instance.edtNome,
            lblNomeAjuda: instance.lblNomeAjuda,
            swAtiva: instance.swAtiva,
            swAudio: instance.swAudio,
            edtPtz: instance.edtPtz,
            layProcurar: instance.layProcurar,
            btnProcurar: instance.btnProcurar,
            lblPtzAjuda: instance.lblPtzAjuda,
            lblCaminhos: instance.lblCaminhos,
            lblCaminhosAjuda: instance.lblCaminhosAjuda,
            drRotas: instance.drRotas,
            pnlRota: instance.pnlRota,
            layRotaTopo: instance.layRotaTopo,
            btnRemoverRota: instance.btnRemoverRota,
            lblRotaTitulo: instance.lblRotaTitulo,
            edtRotaUrl: instance.edtRotaUrl,
            edtRotaUsuario: instance.edtRotaUsuario,
            edtRotaSenha: instance.edtRotaSenha,
            edtRotaTransporte: instance.edtRotaTransporte,
            lblRotaAjuda: instance.lblRotaAjuda,
            layNovaRota: instance.layNovaRota,
            btnNovaRota: instance.btnNovaRota,
            lblMsg: instance.lblMsg,
            cdsRotas: instance.cdsRotas,
            fldRotaUrl: instance.fldRotaUrl,
            dsRotas: instance.dsRotas,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraCameraServ aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraCameraServ chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraCameraServComponents> {
        ui.form_components(ui.find_path("fraCameraServ")?)
    }

    /// Cria o fraCameraServ (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraCameraServ")
    }

    /// Cria mais um fraCameraServ dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraCameraServ`, `fraCameraServ2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraCameraServComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraCameraServ")?;
        let name = ui.free_name_in(parent, "fraCameraServ");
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

    /// Os componentes de uma instância do fraCameraServ (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraCameraServComponents> {
        ui.form_components(root)
    }

    /// O fraCameraServ aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraCameraServ, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraCameraServ> {
        ui.form_instance(ui.find_path("fraCameraServ")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraCameraServ> {
        let form = ui.find_path("fraCameraServ")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnVoltar" => Some(self.btnVoltar),
            "btnSalvar" => Some(self.btnSalvar),
            "btnProcurar" => Some(self.btnProcurar),
            "btnRemoverRota" => Some(self.btnRemoverRota),
            "btnNovaRota" => Some(self.btnNovaRota),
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
            "cdsRotas" => Some(self.cdsRotas),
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
            "drRotas" => Some(self.drRotas),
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
            "dsRotas" => Some(self.dsRotas),
            _ => None,
        }
    }

    /// O DataSource que disparou o evento (`None` se o `sender` não é um DataSource deste form).
    pub fn sender_as_data_source(&self, ui: &Ui, sender: ComponentId) -> Option<DataSource> {
        self.find_data_source(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtNome" => Some(self.edtNome),
            "edtPtz" => Some(self.edtPtz),
            "edtRotaUrl" => Some(self.edtRotaUrl),
            "edtRotaUsuario" => Some(self.edtRotaUsuario),
            "edtRotaSenha" => Some(self.edtRotaSenha),
            "edtRotaTransporte" => Some(self.edtRotaTransporte),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Field deste form com o nome (`None` se não há um Field com ele).
    pub fn find_field(&self, name: &str) -> Option<Field> {
        match name {
            "fldRotaUrl" => Some(self.fldRotaUrl),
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
            "lblAviso" => Some(self.lblAviso),
            "lblNomeAjuda" => Some(self.lblNomeAjuda),
            "lblPtzAjuda" => Some(self.lblPtzAjuda),
            "lblCaminhos" => Some(self.lblCaminhos),
            "lblCaminhosAjuda" => Some(self.lblCaminhosAjuda),
            "lblRotaTitulo" => Some(self.lblRotaTitulo),
            "lblRotaAjuda" => Some(self.lblRotaAjuda),
            "lblMsg" => Some(self.lblMsg),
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
            "layProcurar" => Some(self.layProcurar),
            "layRotaTopo" => Some(self.layRotaTopo),
            "layNovaRota" => Some(self.layNovaRota),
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
            "pnlRota" => Some(self.pnlRota),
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
            "sbForm" => Some(self.sbForm),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }

    /// O Switch deste form com o nome (`None` se não há um Switch com ele).
    pub fn find_switch(&self, name: &str) -> Option<Switch> {
        match name {
            "swAtiva" => Some(self.swAtiva),
            "swAudio" => Some(self.swAudio),
            _ => None,
        }
    }

    /// O Switch que disparou o evento (`None` se o `sender` não é um Switch deste form).
    pub fn sender_as_switch(&self, ui: &Ui, sender: ComponentId) -> Option<Switch> {
        self.find_switch(ui.name(sender)?)
    }
}
