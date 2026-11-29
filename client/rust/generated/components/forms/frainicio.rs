
/// O form fraInicio: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraInicio {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnServidores: Button,
    pub btnAtualizar: Button,
    pub btnModo: Button,
    pub lblTitulo: Label,
    pub drLista: DataRepeater,
    pub linItem: Layout,
    pub pnlSecao: Panel,
    pub icoSecao: Icon,
    pub btnSecao: Button,
    pub lblConta: Label,
    pub lblSecao: Label,
    pub crdItem: Panel,
    pub layPinEstado: Layout,
    pub pinEstado: Panel,
    pub icoDir: Icon,
    pub btnLado: Button,
    pub layTexto: Layout,
    pub lblNome: Label,
    pub lblSub: Label,
    pub lblVazio: Label,
    pub drGrade: DataRepeater,
    pub linGrade: Layout,
    pub crdGrade: Panel,
    pub layRodapeG: Layout,
    pub layPinG: Layout,
    pub pinG: Panel,
    pub lblNomeG: Label,
    pub imgGrade: Image,
    pub lblSemPrevia: Label,
    pub cdsLista: ClientDataSet,
    pub fldListaTipo: Field,
    pub fldListaEscopo: Field,
    pub fldListaTitulo: Field,
    pub fldListaSub: Field,
    pub fldListaConta: Field,
    pub fldListaViva: Field,
    pub fldListaSabe: Field,
    pub fldListaServidor: Field,
    pub dsLista: DataSource,
    pub cdsGrade: ClientDataSet,
    pub fldGradeEscopo: Field,
    pub fldGradeTitulo: Field,
    pub dsGrade: DataSource,
    pub tmPrevias: Timer,
    pub data: super::frainicio::Data,
}

/// Os componentes do fraInicio sem o estado, para o código fora dos handlers
/// (`FraInicio::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraInicioComponents {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnServidores: Button,
    pub btnAtualizar: Button,
    pub btnModo: Button,
    pub lblTitulo: Label,
    pub drLista: DataRepeater,
    pub linItem: Layout,
    pub pnlSecao: Panel,
    pub icoSecao: Icon,
    pub btnSecao: Button,
    pub lblConta: Label,
    pub lblSecao: Label,
    pub crdItem: Panel,
    pub layPinEstado: Layout,
    pub pinEstado: Panel,
    pub icoDir: Icon,
    pub btnLado: Button,
    pub layTexto: Layout,
    pub lblNome: Label,
    pub lblSub: Label,
    pub lblVazio: Label,
    pub drGrade: DataRepeater,
    pub linGrade: Layout,
    pub crdGrade: Panel,
    pub layRodapeG: Layout,
    pub layPinG: Layout,
    pub pinG: Panel,
    pub lblNomeG: Label,
    pub imgGrade: Image,
    pub lblSemPrevia: Label,
    pub cdsLista: ClientDataSet,
    pub fldListaTipo: Field,
    pub fldListaEscopo: Field,
    pub fldListaTitulo: Field,
    pub fldListaSub: Field,
    pub fldListaConta: Field,
    pub fldListaViva: Field,
    pub fldListaSabe: Field,
    pub fldListaServidor: Field,
    pub dsLista: DataSource,
    pub cdsGrade: ClientDataSet,
    pub fldGradeEscopo: Field,
    pub fldGradeTitulo: Field,
    pub dsGrade: DataSource,
    pub tmPrevias: Timer,
}

/// Uma linha do `drLista` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FraInicioDrListaRow {
    pub index: usize,
    pub linItem: Layout,
    pub pnlSecao: Panel,
    pub icoSecao: Icon,
    pub btnSecao: Button,
    pub lblConta: Label,
    pub lblSecao: Label,
    pub crdItem: Panel,
    pub layPinEstado: Layout,
    pub pinEstado: Panel,
    pub icoDir: Icon,
    pub btnLado: Button,
    pub layTexto: Layout,
    pub lblNome: Label,
    pub lblSub: Label,
    pub lblVazio: Label,
}

/// Uma linha do `drGrade` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FraInicioDrGradeRow {
    pub index: usize,
    pub linGrade: Layout,
    pub crdGrade: Panel,
    pub layRodapeG: Layout,
    pub layPinG: Layout,
    pub pinG: Panel,
    pub lblNomeG: Label,
    pub imgGrade: Image,
    pub lblSemPrevia: Label,
}

impl FraInicioComponents {
    /// A linha do item `index` do `drLista` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drLista_row(&self, ui: &Ui, index: usize) -> Option<FraInicioDrListaRow> {
        Some(FraInicioDrListaRow {
            index,
            linItem: Layout { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.linItem.id)? },
            pnlSecao: Panel { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.pnlSecao.id)? },
            icoSecao: Icon { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.icoSecao.id)? },
            btnSecao: Button { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.btnSecao.id)? },
            lblConta: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblConta.id)? },
            lblSecao: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblSecao.id)? },
            crdItem: Panel { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.crdItem.id)? },
            layPinEstado: Layout { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.layPinEstado.id)? },
            pinEstado: Panel { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.pinEstado.id)? },
            icoDir: Icon { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.icoDir.id)? },
            btnLado: Button { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.btnLado.id)? },
            layTexto: Layout { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.layTexto.id)? },
            lblNome: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblNome.id)? },
            lblSub: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblSub.id)? },
            lblVazio: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblVazio.id)? },
        })
    }

    /// A linha do `drLista` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drLista_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraInicioDrListaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drLista.id, component)?;
        self.drLista_row(ui, index)
    }

    /// A linha do item `index` do `drGrade` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drGrade_row(&self, ui: &Ui, index: usize) -> Option<FraInicioDrGradeRow> {
        Some(FraInicioDrGradeRow {
            index,
            linGrade: Layout { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.linGrade.id)? },
            crdGrade: Panel { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.crdGrade.id)? },
            layRodapeG: Layout { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.layRodapeG.id)? },
            layPinG: Layout { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.layPinG.id)? },
            pinG: Panel { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.pinG.id)? },
            lblNomeG: Label { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.lblNomeG.id)? },
            imgGrade: Image { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.imgGrade.id)? },
            lblSemPrevia: Label { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.lblSemPrevia.id)? },
        })
    }

    /// A linha do `drGrade` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drGrade_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraInicioDrGradeRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drGrade.id, component)?;
        self.drGrade_row(ui, index)
    }

}

impl std::ops::Deref for FraInicio {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraInicio {
    /// A linha do item `index` do `drLista` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drLista_row(&self, ui: &Ui, index: usize) -> Option<FraInicioDrListaRow> {
        Some(FraInicioDrListaRow {
            index,
            linItem: Layout { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.linItem.id)? },
            pnlSecao: Panel { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.pnlSecao.id)? },
            icoSecao: Icon { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.icoSecao.id)? },
            btnSecao: Button { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.btnSecao.id)? },
            lblConta: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblConta.id)? },
            lblSecao: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblSecao.id)? },
            crdItem: Panel { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.crdItem.id)? },
            layPinEstado: Layout { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.layPinEstado.id)? },
            pinEstado: Panel { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.pinEstado.id)? },
            icoDir: Icon { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.icoDir.id)? },
            btnLado: Button { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.btnLado.id)? },
            layTexto: Layout { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.layTexto.id)? },
            lblNome: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblNome.id)? },
            lblSub: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblSub.id)? },
            lblVazio: Label { id: aylis::prelude::VirtualList::part(ui, self.drLista.id, index, self.lblVazio.id)? },
        })
    }

    /// A linha do `drLista` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drLista_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraInicioDrListaRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drLista.id, component)?;
        self.drLista_row(ui, index)
    }

    /// A linha do item `index` do `drGrade` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela.
    pub fn drGrade_row(&self, ui: &Ui, index: usize) -> Option<FraInicioDrGradeRow> {
        Some(FraInicioDrGradeRow {
            index,
            linGrade: Layout { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.linGrade.id)? },
            crdGrade: Panel { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.crdGrade.id)? },
            layRodapeG: Layout { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.layRodapeG.id)? },
            layPinG: Layout { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.layPinG.id)? },
            pinG: Panel { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.pinG.id)? },
            lblNomeG: Label { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.lblNomeG.id)? },
            imgGrade: Image { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.imgGrade.id)? },
            lblSemPrevia: Label { id: aylis::prelude::VirtualList::part(ui, self.drGrade.id, index, self.lblSemPrevia.id)? },
        })
    }

    /// A linha do `drGrade` em que está `component` (quem disparou um clique dentro da linha).
    pub fn drGrade_row_of(&self, ui: &Ui, component: ComponentId) -> Option<FraInicioDrGradeRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.drGrade.id, component)?;
        self.drGrade_row(ui, index)
    }

    /// Monta a instância de um fraInicio recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlTopo: Panel { id: handles::resolve(ui, root, "pnlTopo", "Panel", &mut problems) },
            btnServidores: Button { id: handles::resolve(ui, root, "btnServidores", "Button", &mut problems) },
            btnAtualizar: Button { id: handles::resolve(ui, root, "btnAtualizar", "Button", &mut problems) },
            btnModo: Button { id: handles::resolve(ui, root, "btnModo", "Button", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            drLista: DataRepeater { id: handles::resolve(ui, root, "drLista", "DataRepeater", &mut problems) },
            linItem: Layout { id: handles::resolve(ui, root, "linItem", "Layout", &mut problems) },
            pnlSecao: Panel { id: handles::resolve(ui, root, "pnlSecao", "Panel", &mut problems) },
            icoSecao: Icon { id: handles::resolve(ui, root, "icoSecao", "Icon", &mut problems) },
            btnSecao: Button { id: handles::resolve(ui, root, "btnSecao", "Button", &mut problems) },
            lblConta: Label { id: handles::resolve(ui, root, "lblConta", "Label", &mut problems) },
            lblSecao: Label { id: handles::resolve(ui, root, "lblSecao", "Label", &mut problems) },
            crdItem: Panel { id: handles::resolve(ui, root, "crdItem", "Panel", &mut problems) },
            layPinEstado: Layout { id: handles::resolve(ui, root, "layPinEstado", "Layout", &mut problems) },
            pinEstado: Panel { id: handles::resolve(ui, root, "pinEstado", "Panel", &mut problems) },
            icoDir: Icon { id: handles::resolve(ui, root, "icoDir", "Icon", &mut problems) },
            btnLado: Button { id: handles::resolve(ui, root, "btnLado", "Button", &mut problems) },
            layTexto: Layout { id: handles::resolve(ui, root, "layTexto", "Layout", &mut problems) },
            lblNome: Label { id: handles::resolve(ui, root, "lblNome", "Label", &mut problems) },
            lblSub: Label { id: handles::resolve(ui, root, "lblSub", "Label", &mut problems) },
            lblVazio: Label { id: handles::resolve(ui, root, "lblVazio", "Label", &mut problems) },
            drGrade: DataRepeater { id: handles::resolve(ui, root, "drGrade", "DataRepeater", &mut problems) },
            linGrade: Layout { id: handles::resolve(ui, root, "linGrade", "Layout", &mut problems) },
            crdGrade: Panel { id: handles::resolve(ui, root, "crdGrade", "Panel", &mut problems) },
            layRodapeG: Layout { id: handles::resolve(ui, root, "layRodapeG", "Layout", &mut problems) },
            layPinG: Layout { id: handles::resolve(ui, root, "layPinG", "Layout", &mut problems) },
            pinG: Panel { id: handles::resolve(ui, root, "pinG", "Panel", &mut problems) },
            lblNomeG: Label { id: handles::resolve(ui, root, "lblNomeG", "Label", &mut problems) },
            imgGrade: Image { id: handles::resolve(ui, root, "imgGrade", "Image", &mut problems) },
            lblSemPrevia: Label { id: handles::resolve(ui, root, "lblSemPrevia", "Label", &mut problems) },
            cdsLista: ClientDataSet { id: handles::resolve(ui, root, "cdsLista", "ClientDataSet", &mut problems) },
            fldListaTipo: Field { id: handles::resolve(ui, root, "fldListaTipo", "Field", &mut problems) },
            fldListaEscopo: Field { id: handles::resolve(ui, root, "fldListaEscopo", "Field", &mut problems) },
            fldListaTitulo: Field { id: handles::resolve(ui, root, "fldListaTitulo", "Field", &mut problems) },
            fldListaSub: Field { id: handles::resolve(ui, root, "fldListaSub", "Field", &mut problems) },
            fldListaConta: Field { id: handles::resolve(ui, root, "fldListaConta", "Field", &mut problems) },
            fldListaViva: Field { id: handles::resolve(ui, root, "fldListaViva", "Field", &mut problems) },
            fldListaSabe: Field { id: handles::resolve(ui, root, "fldListaSabe", "Field", &mut problems) },
            fldListaServidor: Field { id: handles::resolve(ui, root, "fldListaServidor", "Field", &mut problems) },
            dsLista: DataSource { id: handles::resolve(ui, root, "dsLista", "DataSource", &mut problems) },
            cdsGrade: ClientDataSet { id: handles::resolve(ui, root, "cdsGrade", "ClientDataSet", &mut problems) },
            fldGradeEscopo: Field { id: handles::resolve(ui, root, "fldGradeEscopo", "Field", &mut problems) },
            fldGradeTitulo: Field { id: handles::resolve(ui, root, "fldGradeTitulo", "Field", &mut problems) },
            dsGrade: DataSource { id: handles::resolve(ui, root, "dsGrade", "DataSource", &mut problems) },
            tmPrevias: Timer { id: handles::resolve(ui, root, "tmPrevias", "Timer", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraInicio não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraInicioComponents {
            form: instance.form,
            pnlTopo: instance.pnlTopo,
            btnServidores: instance.btnServidores,
            btnAtualizar: instance.btnAtualizar,
            btnModo: instance.btnModo,
            lblTitulo: instance.lblTitulo,
            drLista: instance.drLista,
            linItem: instance.linItem,
            pnlSecao: instance.pnlSecao,
            icoSecao: instance.icoSecao,
            btnSecao: instance.btnSecao,
            lblConta: instance.lblConta,
            lblSecao: instance.lblSecao,
            crdItem: instance.crdItem,
            layPinEstado: instance.layPinEstado,
            pinEstado: instance.pinEstado,
            icoDir: instance.icoDir,
            btnLado: instance.btnLado,
            layTexto: instance.layTexto,
            lblNome: instance.lblNome,
            lblSub: instance.lblSub,
            lblVazio: instance.lblVazio,
            drGrade: instance.drGrade,
            linGrade: instance.linGrade,
            crdGrade: instance.crdGrade,
            layRodapeG: instance.layRodapeG,
            layPinG: instance.layPinG,
            pinG: instance.pinG,
            lblNomeG: instance.lblNomeG,
            imgGrade: instance.imgGrade,
            lblSemPrevia: instance.lblSemPrevia,
            cdsLista: instance.cdsLista,
            fldListaTipo: instance.fldListaTipo,
            fldListaEscopo: instance.fldListaEscopo,
            fldListaTitulo: instance.fldListaTitulo,
            fldListaSub: instance.fldListaSub,
            fldListaConta: instance.fldListaConta,
            fldListaViva: instance.fldListaViva,
            fldListaSabe: instance.fldListaSabe,
            fldListaServidor: instance.fldListaServidor,
            dsLista: instance.dsLista,
            cdsGrade: instance.cdsGrade,
            fldGradeEscopo: instance.fldGradeEscopo,
            fldGradeTitulo: instance.fldGradeTitulo,
            dsGrade: instance.dsGrade,
            tmPrevias: instance.tmPrevias,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraInicio aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraInicio chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraInicioComponents> {
        ui.form_components(ui.find_path("fraInicio")?)
    }

    /// Cria o fraInicio (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraInicio")
    }

    /// Cria mais um fraInicio dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraInicio`, `fraInicio2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraInicioComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraInicio")?;
        let name = ui.free_name_in(parent, "fraInicio");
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

    /// Os componentes de uma instância do fraInicio (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraInicioComponents> {
        ui.form_components(root)
    }

    /// O fraInicio aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraInicio, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraInicio> {
        ui.form_instance(ui.find_path("fraInicio")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraInicio> {
        let form = ui.find_path("fraInicio")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnServidores" => Some(self.btnServidores),
            "btnAtualizar" => Some(self.btnAtualizar),
            "btnModo" => Some(self.btnModo),
            "btnSecao" => Some(self.btnSecao),
            "btnLado" => Some(self.btnLado),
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
            "cdsGrade" => Some(self.cdsGrade),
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
            "drGrade" => Some(self.drGrade),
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
            "dsGrade" => Some(self.dsGrade),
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
            "fldListaTipo" => Some(self.fldListaTipo),
            "fldListaEscopo" => Some(self.fldListaEscopo),
            "fldListaTitulo" => Some(self.fldListaTitulo),
            "fldListaSub" => Some(self.fldListaSub),
            "fldListaConta" => Some(self.fldListaConta),
            "fldListaViva" => Some(self.fldListaViva),
            "fldListaSabe" => Some(self.fldListaSabe),
            "fldListaServidor" => Some(self.fldListaServidor),
            "fldGradeEscopo" => Some(self.fldGradeEscopo),
            "fldGradeTitulo" => Some(self.fldGradeTitulo),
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
            "icoSecao" => Some(self.icoSecao),
            "icoDir" => Some(self.icoDir),
            _ => None,
        }
    }

    /// O Icon que disparou o evento (`None` se o `sender` não é um Icon deste form).
    pub fn sender_as_icon(&self, ui: &Ui, sender: ComponentId) -> Option<Icon> {
        self.find_icon(ui.name(sender)?)
    }

    /// O Image deste form com o nome (`None` se não há um Image com ele).
    pub fn find_image(&self, name: &str) -> Option<Image> {
        match name {
            "imgGrade" => Some(self.imgGrade),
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
            "lblConta" => Some(self.lblConta),
            "lblSecao" => Some(self.lblSecao),
            "lblNome" => Some(self.lblNome),
            "lblSub" => Some(self.lblSub),
            "lblVazio" => Some(self.lblVazio),
            "lblNomeG" => Some(self.lblNomeG),
            "lblSemPrevia" => Some(self.lblSemPrevia),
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
            "layPinEstado" => Some(self.layPinEstado),
            "layTexto" => Some(self.layTexto),
            "linGrade" => Some(self.linGrade),
            "layRodapeG" => Some(self.layRodapeG),
            "layPinG" => Some(self.layPinG),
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
            "pnlSecao" => Some(self.pnlSecao),
            "crdItem" => Some(self.crdItem),
            "pinEstado" => Some(self.pinEstado),
            "crdGrade" => Some(self.crdGrade),
            "pinG" => Some(self.pinG),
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
            "tmPrevias" => Some(self.tmPrevias),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }
}
