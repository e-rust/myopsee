
/// O form fraPosicoes: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraPosicoes {
    pub form: Form,
    pub pnlCaixa: Panel,
    pub lblTitulo: Label,
    pub lblAjuda: Label,
    pub drLista: DataRepeater,
    pub pnlLinha: Panel,
    pub btnApagar: Button,
    pub btnGuardar: Button,
    pub lblNome: Label,
    pub layAcoes: Layout,
    pub btnFechar: Button,
    pub btnNova: Button,
    pub tmrDesarmar: Timer,
    pub cdsLista: ClientDataSet,
    pub fldListaValor: Field,
    pub fldListaNome: Field,
    pub dsLista: DataSource,
    pub data: super::fraposicoes::Data,
}

/// Os componentes do fraPosicoes sem o estado, para o código fora dos handlers
/// (`FraPosicoes::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraPosicoesComponents {
    pub form: Form,
    pub pnlCaixa: Panel,
    pub lblTitulo: Label,
    pub lblAjuda: Label,
    pub drLista: DataRepeater,
    pub pnlLinha: Panel,
    pub btnApagar: Button,
    pub btnGuardar: Button,
    pub lblNome: Label,
    pub layAcoes: Layout,
    pub btnFechar: Button,
    pub btnNova: Button,
    pub tmrDesarmar: Timer,
    pub cdsLista: ClientDataSet,
    pub fldListaValor: Field,
    pub fldListaNome: Field,
    pub dsLista: DataSource,
}

/// Uma linha do `drLista` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FraPosicoesDrListaRow {
    pub index: usize,
    pub pnlLinha: Panel,
    pub btnApagar: Button,
    pub btnGuardar: Button,
    pub lblNome: Label,
}

impl FraPosicoesComponents {
    /// A linha do item `index` do `drLista` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drLista_row(&self, ui: &Ui, index: usize) -> Option<FraPosicoesDrListaRow> {
        Some(FraPosicoesDrListaRow {
            index,
            pnlLinha: Panel { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.pnlLinha.id)? },
            btnApagar: Button { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.btnApagar.id)? },
            btnGuardar: Button { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.btnGuardar.id)? },
            lblNome: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblNome.id)? },
        })
    }

    /// A linha do `drLista` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drLista_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraPosicoesDrListaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drLista.id, component)?;
        self.drLista_row(ui, index)
    }

}

impl std::ops::Deref for FraPosicoes {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraPosicoes {
    /// A linha do item `index` do `drLista` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drLista_row(&self, ui: &Ui, index: usize) -> Option<FraPosicoesDrListaRow> {
        Some(FraPosicoesDrListaRow {
            index,
            pnlLinha: Panel { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.pnlLinha.id)? },
            btnApagar: Button { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.btnApagar.id)? },
            btnGuardar: Button { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.btnGuardar.id)? },
            lblNome: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblNome.id)? },
        })
    }

    /// A linha do `drLista` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drLista_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraPosicoesDrListaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drLista.id, component)?;
        self.drLista_row(ui, index)
    }

    /// Monta a instância de um fraPosicoes recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlCaixa: Panel { id: handles::resolve(ui, root, "pnlCaixa", "Panel", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            lblAjuda: Label { id: handles::resolve(ui, root, "lblAjuda", "Label", &mut problems) },
            drLista: DataRepeater { id: handles::resolve(ui, root, "drLista", "DataRepeater", &mut problems) },
            pnlLinha: Panel { id: handles::resolve(ui, root, "pnlLinha", "Panel", &mut problems) },
            btnApagar: Button { id: handles::resolve(ui, root, "btnApagar", "Button", &mut problems) },
            btnGuardar: Button { id: handles::resolve(ui, root, "btnGuardar", "Button", &mut problems) },
            lblNome: Label { id: handles::resolve(ui, root, "lblNome", "Label", &mut problems) },
            layAcoes: Layout { id: handles::resolve(ui, root, "layAcoes", "Layout", &mut problems) },
            btnFechar: Button { id: handles::resolve(ui, root, "btnFechar", "Button", &mut problems) },
            btnNova: Button { id: handles::resolve(ui, root, "btnNova", "Button", &mut problems) },
            tmrDesarmar: Timer { id: handles::resolve(ui, root, "tmrDesarmar", "Timer", &mut problems) },
            cdsLista: ClientDataSet { id: handles::resolve(ui, root, "cdsLista", "ClientDataSet", &mut problems) },
            fldListaValor: Field { id: handles::resolve(ui, root, "fldListaValor", "Field", &mut problems) },
            fldListaNome: Field { id: handles::resolve(ui, root, "fldListaNome", "Field", &mut problems) },
            dsLista: DataSource { id: handles::resolve(ui, root, "dsLista", "DataSource", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraPosicoes não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraPosicoesComponents {
            form: instance.form,
            pnlCaixa: instance.pnlCaixa,
            lblTitulo: instance.lblTitulo,
            lblAjuda: instance.lblAjuda,
            drLista: instance.drLista,
            pnlLinha: instance.pnlLinha,
            btnApagar: instance.btnApagar,
            btnGuardar: instance.btnGuardar,
            lblNome: instance.lblNome,
            layAcoes: instance.layAcoes,
            btnFechar: instance.btnFechar,
            btnNova: instance.btnNova,
            tmrDesarmar: instance.tmrDesarmar,
            cdsLista: instance.cdsLista,
            fldListaValor: instance.fldListaValor,
            fldListaNome: instance.fldListaNome,
            dsLista: instance.dsLista,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraPosicoes aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraPosicoes chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraPosicoesComponents> {
        ui.form_components(ui.find_path("fraPosicoes")?)
    }

    /// Cria o fraPosicoes (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraPosicoes")
    }

    /// Cria mais um fraPosicoes dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraPosicoes`, `fraPosicoes2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraPosicoesComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraPosicoes")?;
        let name = ui.free_name_in(parent, "fraPosicoes");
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

    /// Os componentes de uma instância do fraPosicoes (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraPosicoesComponents> {
        ui.form_components(root)
    }

    /// O fraPosicoes aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraPosicoes, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraPosicoes> {
        ui.form_instance(ui.find_path("fraPosicoes")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraPosicoes> {
        let form = ui.find_path("fraPosicoes")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnApagar" => Some(self.btnApagar),
            "btnGuardar" => Some(self.btnGuardar),
            "btnFechar" => Some(self.btnFechar),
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
            "fldListaValor" => Some(self.fldListaValor),
            "fldListaNome" => Some(self.fldListaNome),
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
            "lblAjuda" => Some(self.lblAjuda),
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
            "pnlCaixa" => Some(self.pnlCaixa),
            "pnlLinha" => Some(self.pnlLinha),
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
            "tmrDesarmar" => Some(self.tmrDesarmar),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }
}
