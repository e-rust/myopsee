
/// O form fraServidores: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraServidores {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub lblTitulo: Label,
    pub lblVazio: Label,
    pub drLista: DataRepeater,
    pub linItem: Layout,
    pub crdItem: Panel,
    pub icoDir: Icon,
    pub btnLado: Button,
    pub layTexto: Layout,
    pub lblNome: Label,
    pub lblSub: Label,
    pub btnNovo: Button,
    pub cdsLista: ClientDataSet,
    pub fldListaNome: Field,
    pub fldListaSub: Field,
    pub dsLista: DataSource,
    pub data: super::fraservidores::Data,
}

/// Os componentes do fraServidores sem o estado, para o código fora dos handlers
/// (`FraServidores::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraServidoresComponents {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub lblTitulo: Label,
    pub lblVazio: Label,
    pub drLista: DataRepeater,
    pub linItem: Layout,
    pub crdItem: Panel,
    pub icoDir: Icon,
    pub btnLado: Button,
    pub layTexto: Layout,
    pub lblNome: Label,
    pub lblSub: Label,
    pub btnNovo: Button,
    pub cdsLista: ClientDataSet,
    pub fldListaNome: Field,
    pub fldListaSub: Field,
    pub dsLista: DataSource,
}

/// Uma linha do `drLista` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FraServidoresDrListaRow {
    pub index: usize,
    pub linItem: Layout,
    pub crdItem: Panel,
    pub icoDir: Icon,
    pub btnLado: Button,
    pub layTexto: Layout,
    pub lblNome: Label,
    pub lblSub: Label,
}

impl FraServidoresComponents {
    /// A linha do item `index` do `drLista` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drLista_row(&self, ui: &Ui, index: usize) -> Option<FraServidoresDrListaRow> {
        Some(FraServidoresDrListaRow {
            index,
            linItem: Layout { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.linItem.id)? },
            crdItem: Panel { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.crdItem.id)? },
            icoDir: Icon { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.icoDir.id)? },
            btnLado: Button { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.btnLado.id)? },
            layTexto: Layout { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.layTexto.id)? },
            lblNome: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblNome.id)? },
            lblSub: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblSub.id)? },
        })
    }

    /// A linha do `drLista` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drLista_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraServidoresDrListaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drLista.id, component)?;
        self.drLista_row(ui, index)
    }

}

impl std::ops::Deref for FraServidores {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraServidores {
    /// A linha do item `index` do `drLista` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drLista_row(&self, ui: &Ui, index: usize) -> Option<FraServidoresDrListaRow> {
        Some(FraServidoresDrListaRow {
            index,
            linItem: Layout { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.linItem.id)? },
            crdItem: Panel { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.crdItem.id)? },
            icoDir: Icon { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.icoDir.id)? },
            btnLado: Button { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.btnLado.id)? },
            layTexto: Layout { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.layTexto.id)? },
            lblNome: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblNome.id)? },
            lblSub: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblSub.id)? },
        })
    }

    /// A linha do `drLista` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drLista_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraServidoresDrListaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drLista.id, component)?;
        self.drLista_row(ui, index)
    }

    /// Monta a instância de um fraServidores recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlTopo: Panel { id: handles::resolve(ui, root, "pnlTopo", "Panel", &mut problems) },
            btnVoltar: Button { id: handles::resolve(ui, root, "btnVoltar", "Button", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lblVazio: Label { id: handles::resolve(ui, root, "lblVazio", "Label", &mut problems) },
            drLista: DataRepeater { id: handles::resolve(ui, root, "drLista", "DataRepeater", &mut problems) },
            linItem: Layout { id: handles::resolve(ui, root, "linItem", "Layout", &mut problems) },
            crdItem: Panel { id: handles::resolve(ui, root, "crdItem", "Panel", &mut problems) },
            icoDir: Icon { id: handles::resolve(ui, root, "icoDir", "Icon", &mut problems) },
            btnLado: Button { id: handles::resolve(ui, root, "btnLado", "Button", &mut problems) },
            layTexto: Layout { id: handles::resolve(ui, root, "layTexto", "Layout", &mut problems) },
            lblNome: Label { id: handles::resolve(ui, root, "lblNome", "Label", &mut problems) },
            lblSub: Label { id: handles::resolve(ui, root, "lblSub", "Label", &mut problems) },
            btnNovo: Button { id: handles::resolve(ui, root, "btnNovo", "Button", &mut problems) },
            cdsLista: ClientDataSet { id: handles::resolve(ui, root, "cdsLista", "ClientDataSet", &mut problems) },
            fldListaNome: Field { id: handles::resolve(ui, root, "fldListaNome", "Field", &mut problems) },
            fldListaSub: Field { id: handles::resolve(ui, root, "fldListaSub", "Field", &mut problems) },
            dsLista: DataSource { id: handles::resolve(ui, root, "dsLista", "DataSource", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraServidores não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraServidoresComponents {
            form: instance.form,
            pnlTopo: instance.pnlTopo,
            btnVoltar: instance.btnVoltar,
            lblTitulo: instance.lblTitulo,
            lblVazio: instance.lblVazio,
            drLista: instance.drLista,
            linItem: instance.linItem,
            crdItem: instance.crdItem,
            icoDir: instance.icoDir,
            btnLado: instance.btnLado,
            layTexto: instance.layTexto,
            lblNome: instance.lblNome,
            lblSub: instance.lblSub,
            btnNovo: instance.btnNovo,
            cdsLista: instance.cdsLista,
            fldListaNome: instance.fldListaNome,
            fldListaSub: instance.fldListaSub,
            dsLista: instance.dsLista,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraServidores aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraServidores chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraServidoresComponents> {
        ui.form_components(ui.find_path("fraServidores")?)
    }

    /// Cria o fraServidores (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraServidores")
    }

    /// Cria mais um fraServidores dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraServidores`, `fraServidores2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraServidoresComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraServidores")?;
        let name = ui.free_name_in(parent, "fraServidores");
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

    /// Os componentes de uma instância do fraServidores (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraServidoresComponents> {
        ui.form_components(root)
    }

    /// O fraServidores aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraServidores, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraServidores> {
        ui.form_instance(ui.find_path("fraServidores")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraServidores> {
        let form = ui.find_path("fraServidores")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnVoltar" => Some(self.btnVoltar),
            "btnLado" => Some(self.btnLado),
            "btnNovo" => Some(self.btnNovo),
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

    /// O Field deste form com o nome (`None` se não há um Field com ele).
    pub fn find_field(&self, name: &str) -> Option<Field> {
        match name {
            "fldListaNome" => Some(self.fldListaNome),
            "fldListaSub" => Some(self.fldListaSub),
            _ => None,
        }
    }

    /// O Field que disparou o evento (`None` se o `sender` não é um Field deste form).
    pub fn sender_as_field(&self, ui: &Ui, sender: ComponentId) -> Option<Field> {
        self.find_field(ui.name(sender)?)
    }

    /// O Icon deste form com o nome (`None` se não há um Icon com ele).
    pub fn find_icon(&self, name: &str) -> Option<Icon> {
        match name {
            "icoDir" => Some(self.icoDir),
            _ => None,
        }
    }

    /// O Icon que disparou o evento (`None` se o `sender` não é um Icon deste form).
    pub fn sender_as_icon(&self, ui: &Ui, sender: ComponentId) -> Option<Icon> {
        self.find_icon(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTitulo" => Some(self.lblTitulo),
            "lblVazio" => Some(self.lblVazio),
            "lblNome" => Some(self.lblNome),
            "lblSub" => Some(self.lblSub),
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
            "linItem" => Some(self.linItem),
            "layTexto" => Some(self.layTexto),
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
            "crdItem" => Some(self.crdItem),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
