
/// O form fraWeb: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraWeb {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub lblTitulo: Label,
    pub wvPagina: WebView,
    pub data: super::fraweb::Data,
}

/// Os componentes do fraWeb sem o estado, para o código fora dos handlers
/// (`FraWeb::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraWebComponents {
    pub form: Form,
    pub pnlTopo: Panel,
    pub btnVoltar: Button,
    pub lblTitulo: Label,
    pub wvPagina: WebView,
}

impl std::ops::Deref for FraWeb {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraWeb {
    /// Monta a instância de um fraWeb recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlTopo: Panel { id: handles::resolve(ui, root, "pnlTopo", "Panel", &mut problems) },
            btnVoltar: Button { id: handles::resolve(ui, root, "btnVoltar", "Button", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            wvPagina: WebView { id: handles::resolve(ui, root, "wvPagina", "WebView", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraWeb não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraWebComponents {
            form: instance.form,
            pnlTopo: instance.pnlTopo,
            btnVoltar: instance.btnVoltar,
            lblTitulo: instance.lblTitulo,
            wvPagina: instance.wvPagina,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraWeb aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraWeb chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraWebComponents> {
        ui.form_components(ui.find_path("fraWeb")?)
    }

    /// Cria o fraWeb (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraWeb")
    }

    /// Cria mais um fraWeb dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraWeb`, `fraWeb2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraWebComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraWeb")?;
        let name = ui.free_name_in(parent, "fraWeb");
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

    /// Os componentes de uma instância do fraWeb (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraWebComponents> {
        ui.form_components(root)
    }

    /// O fraWeb aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraWeb, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraWeb> {
        ui.form_instance(ui.find_path("fraWeb")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraWeb> {
        let form = ui.find_path("fraWeb")?;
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

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTitulo" => Some(self.lblTitulo),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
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

    /// O WebView deste form com o nome (`None` se não há um WebView com ele).
    pub fn find_web_view(&self, name: &str) -> Option<WebView> {
        match name {
            "wvPagina" => Some(self.wvPagina),
            _ => None,
        }
    }

    /// O WebView que disparou o evento (`None` se o `sender` não é um WebView deste form).
    pub fn sender_as_web_view(&self, ui: &Ui, sender: ComponentId) -> Option<WebView> {
        self.find_web_view(ui.name(sender)?)
    }
}
