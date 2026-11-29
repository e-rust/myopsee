
/// O form fraParametros: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraParametros {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub btnSalvar: Button,
    pub lblTitulo: Label,
    pub layTopo: Layout,
    pub pnlSenha: Panel,
    pub lblSenhaTitulo: Label,
    pub lblSenhaEstado: Label,
    pub edtSenhaUsuario: Edit,
    pub lblSenhaUsuarioAjuda: Label,
    pub edtSenhaNova: Edit,
    pub edtSenhaRepita: Edit,
    pub lblSenhaErro: Label,
    pub laySenhaAcoes: Layout,
    pub btnSenhaSalvar: Button,
    pub edtFiltro: Edit,
    pub lblErro: Label,
    pub lblVazio: Label,
    pub drLista: DataRepeater,
    pub linItem: Layout,
    pub lblChave: Label,
    pub edtValor: Edit,
    pub divLinha: Divider,
    pub cdsLista: ClientDataSet,
    pub fldListaChave: Field,
    pub fldListaValor: Field,
    pub dsLista: DataSource,
    pub data: super::fraparametros::Data,
}

/// Os componentes do fraParametros sem o estado, para o código fora dos handlers
/// (`FraParametros::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraParametrosComponents {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub btnSalvar: Button,
    pub lblTitulo: Label,
    pub layTopo: Layout,
    pub pnlSenha: Panel,
    pub lblSenhaTitulo: Label,
    pub lblSenhaEstado: Label,
    pub edtSenhaUsuario: Edit,
    pub lblSenhaUsuarioAjuda: Label,
    pub edtSenhaNova: Edit,
    pub edtSenhaRepita: Edit,
    pub lblSenhaErro: Label,
    pub laySenhaAcoes: Layout,
    pub btnSenhaSalvar: Button,
    pub edtFiltro: Edit,
    pub lblErro: Label,
    pub lblVazio: Label,
    pub drLista: DataRepeater,
    pub linItem: Layout,
    pub lblChave: Label,
    pub edtValor: Edit,
    pub divLinha: Divider,
    pub cdsLista: ClientDataSet,
    pub fldListaChave: Field,
    pub fldListaValor: Field,
    pub dsLista: DataSource,
}

/// Uma linha do `drLista` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FraParametrosDrListaRow {
    pub index: usize,
    pub linItem: Layout,
    pub lblChave: Label,
    pub edtValor: Edit,
    pub divLinha: Divider,
}

impl FraParametrosComponents {
    /// A linha do item `index` do `drLista` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drLista_row(&self, ui: &Ui, index: usize) -> Option<FraParametrosDrListaRow> {
        Some(FraParametrosDrListaRow {
            index,
            linItem: Layout { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.linItem.id)? },
            lblChave: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblChave.id)? },
            edtValor: Edit { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.edtValor.id)? },
            divLinha: Divider { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.divLinha.id)? },
        })
    }

    /// A linha do `drLista` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drLista_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraParametrosDrListaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drLista.id, component)?;
        self.drLista_row(ui, index)
    }

}

impl std::ops::Deref for FraParametros {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraParametros {
    /// A linha do item `index` do `drLista` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drLista_row(&self, ui: &Ui, index: usize) -> Option<FraParametrosDrListaRow> {
        Some(FraParametrosDrListaRow {
            index,
            linItem: Layout { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.linItem.id)? },
            lblChave: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblChave.id)? },
            edtValor: Edit { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.edtValor.id)? },
            divLinha: Divider { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.divLinha.id)? },
        })
    }

    /// A linha do `drLista` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drLista_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraParametrosDrListaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drLista.id, component)?;
        self.drLista_row(ui, index)
    }

    /// Monta a instância de um fraParametros recém-criado (o `register` liga). Um componente que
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
            layTopo: Layout { id: handles::resolve(ui, root, "layTopo", "Layout", &mut problems) },
            pnlSenha: Panel { id: handles::resolve(ui, root, "pnlSenha", "Panel", &mut problems) },
            lblSenhaTitulo: Label { id: handles::resolve(ui, root, "lblSenhaTitulo", "Label", &mut problems) },
            lblSenhaEstado: Label { id: handles::resolve(ui, root, "lblSenhaEstado", "Label", &mut problems) },
            edtSenhaUsuario: Edit { id: handles::resolve(ui, root, "edtSenhaUsuario", "Edit", &mut problems) },
            lblSenhaUsuarioAjuda: Label { id: handles::resolve(ui, root, "lblSenhaUsuarioAjuda", "Label", &mut problems) },
            edtSenhaNova: Edit { id: handles::resolve(ui, root, "edtSenhaNova", "Edit", &mut problems) },
            edtSenhaRepita: Edit { id: handles::resolve(ui, root, "edtSenhaRepita", "Edit", &mut problems) },
            lblSenhaErro: Label { id: handles::resolve(ui, root, "lblSenhaErro", "Label", &mut problems) },
            laySenhaAcoes: Layout { id: handles::resolve(ui, root, "laySenhaAcoes", "Layout", &mut problems) },
            btnSenhaSalvar: Button { id: handles::resolve(ui, root, "btnSenhaSalvar", "Button", &mut problems) },
            edtFiltro: Edit { id: handles::resolve(ui, root, "edtFiltro", "Edit", &mut problems) },
            lblErro: Label { id: handles::resolve(ui, root, "lblErro", "Label", &mut problems) },
            lblVazio: Label { id: handles::resolve(ui, root, "lblVazio", "Label", &mut problems) },
            drLista: DataRepeater { id: handles::resolve(ui, root, "drLista", "DataRepeater", &mut problems) },
            linItem: Layout { id: handles::resolve(ui, root, "linItem", "Layout", &mut problems) },
            lblChave: Label { id: handles::resolve(ui, root, "lblChave", "Label", &mut problems) },
            edtValor: Edit { id: handles::resolve(ui, root, "edtValor", "Edit", &mut problems) },
            divLinha: Divider { id: handles::resolve(ui, root, "divLinha", "Divider", &mut problems) },
            cdsLista: ClientDataSet { id: handles::resolve(ui, root, "cdsLista", "ClientDataSet", &mut problems) },
            fldListaChave: Field { id: handles::resolve(ui, root, "fldListaChave", "Field", &mut problems) },
            fldListaValor: Field { id: handles::resolve(ui, root, "fldListaValor", "Field", &mut problems) },
            dsLista: DataSource { id: handles::resolve(ui, root, "dsLista", "DataSource", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraParametros não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraParametrosComponents {
            form: instance.form,
            pnlTopo: instance.pnlTopo,
            btnVoltar: instance.btnVoltar,
            btnSalvar: instance.btnSalvar,
            lblTitulo: instance.lblTitulo,
            layTopo: instance.layTopo,
            pnlSenha: instance.pnlSenha,
            lblSenhaTitulo: instance.lblSenhaTitulo,
            lblSenhaEstado: instance.lblSenhaEstado,
            edtSenhaUsuario: instance.edtSenhaUsuario,
            lblSenhaUsuarioAjuda: instance.lblSenhaUsuarioAjuda,
            edtSenhaNova: instance.edtSenhaNova,
            edtSenhaRepita: instance.edtSenhaRepita,
            lblSenhaErro: instance.lblSenhaErro,
            laySenhaAcoes: instance.laySenhaAcoes,
            btnSenhaSalvar: instance.btnSenhaSalvar,
            edtFiltro: instance.edtFiltro,
            lblErro: instance.lblErro,
            lblVazio: instance.lblVazio,
            drLista: instance.drLista,
            linItem: instance.linItem,
            lblChave: instance.lblChave,
            edtValor: instance.edtValor,
            divLinha: instance.divLinha,
            cdsLista: instance.cdsLista,
            fldListaChave: instance.fldListaChave,
            fldListaValor: instance.fldListaValor,
            dsLista: instance.dsLista,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraParametros aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraParametros chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraParametrosComponents> {
        ui.form_components(ui.find_path("fraParametros")?)
    }

    /// Cria o fraParametros (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraParametros")
    }

    /// Cria mais um fraParametros dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraParametros`, `fraParametros2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraParametrosComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraParametros")?;
        let name = ui.free_name_in(parent, "fraParametros");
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

    /// Os componentes de uma instância do fraParametros (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraParametrosComponents> {
        ui.form_components(root)
    }

    /// O fraParametros aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraParametros, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraParametros> {
        ui.form_instance(ui.find_path("fraParametros")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraParametros> {
        let form = ui.find_path("fraParametros")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnVoltar" => Some(self.btnVoltar),
            "btnSalvar" => Some(self.btnSalvar),
            "btnSenhaSalvar" => Some(self.btnSenhaSalvar),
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
            "cdsLista" => Some(self.cdsLista),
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
            "drLista" => Some(self.drLista),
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
            "dsLista" => Some(self.dsLista),
            _ => None,
        }
    }

    /// O DataSource que disparou o evento (`None` se o `sender` não é um DataSource deste form).
    pub fn sender_as_data_source(&self, ui: &Ui, sender: ComponentId) -> Option<DataSource> {
        self.find_data_source(ui.name(sender)?)
    }

    /// O Divider deste form com o nome (`None` se não há um Divider com ele).
    pub fn find_divider(&self, name: &str) -> Option<Divider> {
        match name {
            "divLinha" => Some(self.divLinha),
            _ => None,
        }
    }

    /// O Divider que disparou o evento (`None` se o `sender` não é um Divider deste form).
    pub fn sender_as_divider(&self, ui: &Ui, sender: ComponentId) -> Option<Divider> {
        self.find_divider(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtSenhaUsuario" => Some(self.edtSenhaUsuario),
            "edtSenhaNova" => Some(self.edtSenhaNova),
            "edtSenhaRepita" => Some(self.edtSenhaRepita),
            "edtFiltro" => Some(self.edtFiltro),
            "edtValor" => Some(self.edtValor),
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
            "fldListaChave" => Some(self.fldListaChave),
            "fldListaValor" => Some(self.fldListaValor),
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
            "lblSenhaTitulo" => Some(self.lblSenhaTitulo),
            "lblSenhaEstado" => Some(self.lblSenhaEstado),
            "lblSenhaUsuarioAjuda" => Some(self.lblSenhaUsuarioAjuda),
            "lblSenhaErro" => Some(self.lblSenhaErro),
            "lblErro" => Some(self.lblErro),
            "lblVazio" => Some(self.lblVazio),
            "lblChave" => Some(self.lblChave),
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
            "layTopo" => Some(self.layTopo),
            "laySenhaAcoes" => Some(self.laySenhaAcoes),
            "linItem" => Some(self.linItem),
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
            "pnlSenha" => Some(self.pnlSenha),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
