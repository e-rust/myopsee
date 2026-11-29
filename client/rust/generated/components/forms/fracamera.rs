
/// O form fraCamera: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraCamera {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub lblTitulo: Label,
    pub sbForm: ScrollBox,
    pub edtNome: Edit,
    pub lblNomeAjuda: Label,
    pub edtUrl: Edit,
    pub lblUrlAjuda: Label,
    pub edtUsuario: Edit,
    pub edtSenha: Edit,
    pub lblSenhaAjuda: Label,
    pub edtPtz: Edit,
    pub layPtz: Layout,
    pub btnProcurar: Button,
    pub lblPtzAjuda: Label,
    pub swAtiva: Switch,
    pub lblErro: Label,
    pub layAcoes: Layout,
    pub btnSalvar: Button,
    pub btnExcluir: Button,
    pub data: super::fracamera::Data,
}

/// Os componentes do fraCamera sem o estado, para o código fora dos handlers
/// (`FraCamera::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraCameraComponents {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub lblTitulo: Label,
    pub sbForm: ScrollBox,
    pub edtNome: Edit,
    pub lblNomeAjuda: Label,
    pub edtUrl: Edit,
    pub lblUrlAjuda: Label,
    pub edtUsuario: Edit,
    pub edtSenha: Edit,
    pub lblSenhaAjuda: Label,
    pub edtPtz: Edit,
    pub layPtz: Layout,
    pub btnProcurar: Button,
    pub lblPtzAjuda: Label,
    pub swAtiva: Switch,
    pub lblErro: Label,
    pub layAcoes: Layout,
    pub btnSalvar: Button,
    pub btnExcluir: Button,
}

impl std::ops::Deref for FraCamera {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraCamera {
    /// Monta a instância de um fraCamera recém-criado (o `register` liga). Um componente que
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
            edtUrl: Edit { id: handles::resolve(ui, root, "edtUrl", "Edit", &mut problems) },
            lblUrlAjuda: Label { id: handles::resolve(ui, root, "lblUrlAjuda", "Label", &mut problems) },
            edtUsuario: Edit { id: handles::resolve(ui, root, "edtUsuario", "Edit", &mut problems) },
            edtSenha: Edit { id: handles::resolve(ui, root, "edtSenha", "Edit", &mut problems) },
            lblSenhaAjuda: Label { id: handles::resolve(ui, root, "lblSenhaAjuda", "Label", &mut problems) },
            edtPtz: Edit { id: handles::resolve(ui, root, "edtPtz", "Edit", &mut problems) },
            layPtz: Layout { id: handles::resolve(ui, root, "layPtz", "Layout", &mut problems) },
            btnProcurar: Button { id: handles::resolve(ui, root, "btnProcurar", "Button", &mut problems) },
            lblPtzAjuda: Label { id: handles::resolve(ui, root, "lblPtzAjuda", "Label", &mut problems) },
            swAtiva: Switch { id: handles::resolve(ui, root, "swAtiva", "Switch", &mut problems) },
            lblErro: Label { id: handles::resolve(ui, root, "lblErro", "Label", &mut problems) },
            layAcoes: Layout { id: handles::resolve(ui, root, "layAcoes", "Layout", &mut problems) },
            btnSalvar: Button { id: handles::resolve(ui, root, "btnSalvar", "Button", &mut problems) },
            btnExcluir: Button { id: handles::resolve(ui, root, "btnExcluir", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraCamera não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraCameraComponents {
            form: instance.form,
            pnlTopo: instance.pnlTopo,
            btnVoltar: instance.btnVoltar,
            lblTitulo: instance.lblTitulo,
            sbForm: instance.sbForm,
            edtNome: instance.edtNome,
            lblNomeAjuda: instance.lblNomeAjuda,
            edtUrl: instance.edtUrl,
            lblUrlAjuda: instance.lblUrlAjuda,
            edtUsuario: instance.edtUsuario,
            edtSenha: instance.edtSenha,
            lblSenhaAjuda: instance.lblSenhaAjuda,
            edtPtz: instance.edtPtz,
            layPtz: instance.layPtz,
            btnProcurar: instance.btnProcurar,
            lblPtzAjuda: instance.lblPtzAjuda,
            swAtiva: instance.swAtiva,
            lblErro: instance.lblErro,
            layAcoes: instance.layAcoes,
            btnSalvar: instance.btnSalvar,
            btnExcluir: instance.btnExcluir,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraCamera aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraCamera chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraCameraComponents> {
        ui.form_components(ui.find_path("fraCamera")?)
    }

    /// Cria o fraCamera (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraCamera")
    }

    /// Cria mais um fraCamera dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraCamera`, `fraCamera2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraCameraComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraCamera")?;
        let name = ui.free_name_in(parent, "fraCamera");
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

    /// Os componentes de uma instância do fraCamera (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraCameraComponents> {
        ui.form_components(root)
    }

    /// O fraCamera aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraCamera, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraCamera> {
        ui.form_instance(ui.find_path("fraCamera")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraCamera> {
        let form = ui.find_path("fraCamera")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnVoltar" => Some(self.btnVoltar),
            "btnProcurar" => Some(self.btnProcurar),
            "btnSalvar" => Some(self.btnSalvar),
            "btnExcluir" => Some(self.btnExcluir),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtNome" => Some(self.edtNome),
            "edtUrl" => Some(self.edtUrl),
            "edtUsuario" => Some(self.edtUsuario),
            "edtSenha" => Some(self.edtSenha),
            "edtPtz" => Some(self.edtPtz),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTitulo" => Some(self.lblTitulo),
            "lblNomeAjuda" => Some(self.lblNomeAjuda),
            "lblUrlAjuda" => Some(self.lblUrlAjuda),
            "lblSenhaAjuda" => Some(self.lblSenhaAjuda),
            "lblPtzAjuda" => Some(self.lblPtzAjuda),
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
            "layPtz" => Some(self.layPtz),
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
            _ => None,
        }
    }

    /// O Switch que disparou o evento (`None` se o `sender` não é um Switch deste form).
    pub fn sender_as_switch(&self, ui: &Ui, sender: ComponentId) -> Option<Switch> {
        self.find_switch(ui.name(sender)?)
    }
}
