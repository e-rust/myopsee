
/// O form fraServidor: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraServidor {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub lblTitulo: Label,
    pub sbForm: ScrollBox,
    pub edtNome: Edit,
    pub lblNomeAjuda: Label,
    pub lblRotas: Label,
    pub drRotas: DataRepeater,
    pub pnlRota: Panel,
    pub edtUrl: Edit,
    pub layRota2: Layout,
    pub swTailscale: Switch,
    pub btnRemover: Button,
    pub lblEstado: Label,
    pub layNovaRota: Layout,
    pub btnNovaRota: Button,
    pub lblTailscale: Label,
    pub lblAcesso: Label,
    pub edtUsuario: Edit,
    pub edtSenha: Edit,
    pub lblSenhaAjuda: Label,
    pub lblAviso: Label,
    pub lblErro: Label,
    pub layAcoes: Layout,
    pub btnSalvar: Button,
    pub btnTestar: Button,
    pub btnExcluir: Button,
    pub cdsRotas: ClientDataSet,
    pub fldRotasUrl: Field,
    pub fldRotasTailscale: Field,
    pub fldRotasEstado: Field,
    pub fldRotasOk: Field,
    pub dsRotas: DataSource,
    pub data: super::fraservidor::Data,
}

/// Os componentes do fraServidor sem o estado, para o código fora dos handlers
/// (`FraServidor::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraServidorComponents {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub lblTitulo: Label,
    pub sbForm: ScrollBox,
    pub edtNome: Edit,
    pub lblNomeAjuda: Label,
    pub lblRotas: Label,
    pub drRotas: DataRepeater,
    pub pnlRota: Panel,
    pub edtUrl: Edit,
    pub layRota2: Layout,
    pub swTailscale: Switch,
    pub btnRemover: Button,
    pub lblEstado: Label,
    pub layNovaRota: Layout,
    pub btnNovaRota: Button,
    pub lblTailscale: Label,
    pub lblAcesso: Label,
    pub edtUsuario: Edit,
    pub edtSenha: Edit,
    pub lblSenhaAjuda: Label,
    pub lblAviso: Label,
    pub lblErro: Label,
    pub layAcoes: Layout,
    pub btnSalvar: Button,
    pub btnTestar: Button,
    pub btnExcluir: Button,
    pub cdsRotas: ClientDataSet,
    pub fldRotasUrl: Field,
    pub fldRotasTailscale: Field,
    pub fldRotasEstado: Field,
    pub fldRotasOk: Field,
    pub dsRotas: DataSource,
}

/// Uma linha do `drRotas` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FraServidorDrRotasRow {
    pub index: usize,
    pub pnlRota: Panel,
    pub edtUrl: Edit,
    pub layRota2: Layout,
    pub swTailscale: Switch,
    pub btnRemover: Button,
    pub lblEstado: Label,
}

impl FraServidorComponents {
    /// A linha do item `index` do `drRotas` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drRotas_row(&self, ui: &Ui, index: usize) -> Option<FraServidorDrRotasRow> {
        Some(FraServidorDrRotasRow {
            index,
            pnlRota: Panel { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.pnlRota.id)? },
            edtUrl: Edit { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.edtUrl.id)? },
            layRota2: Layout { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.layRota2.id)? },
            swTailscale: Switch { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.swTailscale.id)? },
            btnRemover: Button { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.btnRemover.id)? },
            lblEstado: Label { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.lblEstado.id)? },
        })
    }

    /// A linha do `drRotas` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drRotas_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraServidorDrRotasRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drRotas.id, component)?;
        self.drRotas_row(ui, index)
    }

}

impl std::ops::Deref for FraServidor {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraServidor {
    /// A linha do item `index` do `drRotas` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drRotas_row(&self, ui: &Ui, index: usize) -> Option<FraServidorDrRotasRow> {
        Some(FraServidorDrRotasRow {
            index,
            pnlRota: Panel { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.pnlRota.id)? },
            edtUrl: Edit { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.edtUrl.id)? },
            layRota2: Layout { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.layRota2.id)? },
            swTailscale: Switch { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.swTailscale.id)? },
            btnRemover: Button { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.btnRemover.id)? },
            lblEstado: Label { id: aylis::prelude::VirtualList::part(ui, self.drRotas.id, index, self.lblEstado.id)? },
        })
    }

    /// A linha do `drRotas` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drRotas_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraServidorDrRotasRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drRotas.id, component)?;
        self.drRotas_row(ui, index)
    }

    /// Monta a instância de um fraServidor recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlTopo: Panel { id: handles::resolve(ui, root, "pnlTopo", "Panel", &mut problems) },
            btnVoltar: Button { id: handles::resolve(ui, root, "btnVoltar", "Button", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            sbForm: ScrollBox { id: handles::resolve(ui, root, "sbForm", "ScrollBox", &mut problems) },
            edtNome: Edit { id: handles::resolve(ui, root, "edtNome", "Edit", &mut problems) },
            lblNomeAjuda: Label { id: handles::resolve(ui, root, "lblNomeAjuda", "Label", &mut problems) },
            lblRotas: Label { id: handles::resolve(ui, root, "lblRotas", "Label", &mut problems) },
            drRotas: DataRepeater { id: handles::resolve(ui, root, "drRotas", "DataRepeater", &mut problems) },
            pnlRota: Panel { id: handles::resolve(ui, root, "pnlRota", "Panel", &mut problems) },
            edtUrl: Edit { id: handles::resolve(ui, root, "edtUrl", "Edit", &mut problems) },
            layRota2: Layout { id: handles::resolve(ui, root, "layRota2", "Layout", &mut problems) },
            swTailscale: Switch { id: handles::resolve(ui, root, "swTailscale", "Switch", &mut problems) },
            btnRemover: Button { id: handles::resolve(ui, root, "btnRemover", "Button", &mut problems) },
            lblEstado: Label { id: handles::resolve(ui, root, "lblEstado", "Label", &mut problems) },
            layNovaRota: Layout { id: handles::resolve(ui, root, "layNovaRota", "Layout", &mut problems) },
            btnNovaRota: Button { id: handles::resolve(ui, root, "btnNovaRota", "Button", &mut problems) },
            lblTailscale: Label { id: handles::resolve(ui, root, "lblTailscale", "Label", &mut problems) },
            lblAcesso: Label { id: handles::resolve(ui, root, "lblAcesso", "Label", &mut problems) },
            edtUsuario: Edit { id: handles::resolve(ui, root, "edtUsuario", "Edit", &mut problems) },
            edtSenha: Edit { id: handles::resolve(ui, root, "edtSenha", "Edit", &mut problems) },
            lblSenhaAjuda: Label { id: handles::resolve(ui, root, "lblSenhaAjuda", "Label", &mut problems) },
            lblAviso: Label { id: handles::resolve(ui, root, "lblAviso", "Label", &mut problems) },
            lblErro: Label { id: handles::resolve(ui, root, "lblErro", "Label", &mut problems) },
            layAcoes: Layout { id: handles::resolve(ui, root, "layAcoes", "Layout", &mut problems) },
            btnSalvar: Button { id: handles::resolve(ui, root, "btnSalvar", "Button", &mut problems) },
            btnTestar: Button { id: handles::resolve(ui, root, "btnTestar", "Button", &mut problems) },
            btnExcluir: Button { id: handles::resolve(ui, root, "btnExcluir", "Button", &mut problems) },
            cdsRotas: ClientDataSet { id: handles::resolve(ui, root, "cdsRotas", "ClientDataSet", &mut problems) },
            fldRotasUrl: Field { id: handles::resolve(ui, root, "fldRotasUrl", "Field", &mut problems) },
            fldRotasTailscale: Field { id: handles::resolve(ui, root, "fldRotasTailscale", "Field", &mut problems) },
            fldRotasEstado: Field { id: handles::resolve(ui, root, "fldRotasEstado", "Field", &mut problems) },
            fldRotasOk: Field { id: handles::resolve(ui, root, "fldRotasOk", "Field", &mut problems) },
            dsRotas: DataSource { id: handles::resolve(ui, root, "dsRotas", "DataSource", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraServidor não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraServidorComponents {
            form: instance.form,
            pnlTopo: instance.pnlTopo,
            btnVoltar: instance.btnVoltar,
            lblTitulo: instance.lblTitulo,
            sbForm: instance.sbForm,
            edtNome: instance.edtNome,
            lblNomeAjuda: instance.lblNomeAjuda,
            lblRotas: instance.lblRotas,
            drRotas: instance.drRotas,
            pnlRota: instance.pnlRota,
            edtUrl: instance.edtUrl,
            layRota2: instance.layRota2,
            swTailscale: instance.swTailscale,
            btnRemover: instance.btnRemover,
            lblEstado: instance.lblEstado,
            layNovaRota: instance.layNovaRota,
            btnNovaRota: instance.btnNovaRota,
            lblTailscale: instance.lblTailscale,
            lblAcesso: instance.lblAcesso,
            edtUsuario: instance.edtUsuario,
            edtSenha: instance.edtSenha,
            lblSenhaAjuda: instance.lblSenhaAjuda,
            lblAviso: instance.lblAviso,
            lblErro: instance.lblErro,
            layAcoes: instance.layAcoes,
            btnSalvar: instance.btnSalvar,
            btnTestar: instance.btnTestar,
            btnExcluir: instance.btnExcluir,
            cdsRotas: instance.cdsRotas,
            fldRotasUrl: instance.fldRotasUrl,
            fldRotasTailscale: instance.fldRotasTailscale,
            fldRotasEstado: instance.fldRotasEstado,
            fldRotasOk: instance.fldRotasOk,
            dsRotas: instance.dsRotas,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraServidor aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraServidor chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraServidorComponents> {
        ui.form_components(ui.find_path("fraServidor")?)
    }

    /// Cria o fraServidor (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraServidor")
    }

    /// Cria mais um fraServidor dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraServidor`, `fraServidor2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraServidorComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraServidor")?;
        let name = ui.free_name_in(parent, "fraServidor");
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

    /// Os componentes de uma instância do fraServidor (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraServidorComponents> {
        ui.form_components(root)
    }

    /// O fraServidor aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraServidor, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraServidor> {
        ui.form_instance(ui.find_path("fraServidor")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraServidor> {
        let form = ui.find_path("fraServidor")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnVoltar" => Some(self.btnVoltar),
            "btnRemover" => Some(self.btnRemover),
            "btnNovaRota" => Some(self.btnNovaRota),
            "btnSalvar" => Some(self.btnSalvar),
            "btnTestar" => Some(self.btnTestar),
            "btnExcluir" => Some(self.btnExcluir),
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
            "edtUrl" => Some(self.edtUrl),
            "edtUsuario" => Some(self.edtUsuario),
            "edtSenha" => Some(self.edtSenha),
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
            "fldRotasUrl" => Some(self.fldRotasUrl),
            "fldRotasTailscale" => Some(self.fldRotasTailscale),
            "fldRotasEstado" => Some(self.fldRotasEstado),
            "fldRotasOk" => Some(self.fldRotasOk),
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
            "lblNomeAjuda" => Some(self.lblNomeAjuda),
            "lblRotas" => Some(self.lblRotas),
            "lblEstado" => Some(self.lblEstado),
            "lblTailscale" => Some(self.lblTailscale),
            "lblAcesso" => Some(self.lblAcesso),
            "lblSenhaAjuda" => Some(self.lblSenhaAjuda),
            "lblAviso" => Some(self.lblAviso),
            "lblErro" => Some(self.lblErro),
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
            "layRota2" => Some(self.layRota2),
            "layNovaRota" => Some(self.layNovaRota),
            "layAcoes" => Some(self.layAcoes),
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
            "swTailscale" => Some(self.swTailscale),
            _ => None,
        }
    }

    /// O Switch que disparou o evento (`None` se o `sender` não é um Switch deste form).
    pub fn sender_as_switch(&self, ui: &Ui, sender: ComponentId) -> Option<Switch> {
        self.find_switch(ui.name(sender)?)
    }
}
