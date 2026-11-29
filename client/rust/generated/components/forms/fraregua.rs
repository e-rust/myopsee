
/// O form fraRegua: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FraRegua {
    pub form: Form,
    pub pnlRegua: Panel,
    pub data: super::fraregua::Data,
}

/// Os componentes do fraRegua sem o estado, para o código fora dos handlers
/// (`FraRegua::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FraReguaComponents {
    pub form: Form,
    pub pnlRegua: Panel,
}

impl std::ops::Deref for FraRegua {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FraRegua {
    /// Monta a instância de um fraRegua recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlRegua: Panel { id: handles::resolve(ui, root, "pnlRegua", "Panel", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form fraRegua não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FraReguaComponents {
            form: instance.form,
            pnlRegua: instance.pnlRegua,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do fraRegua aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio fraRegua chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FraReguaComponents> {
        ui.form_components(ui.find_path("fraRegua")?)
    }

    /// Cria o fraRegua (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("fraRegua")
    }

    /// Cria mais um fraRegua dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`fraRegua`, `fraRegua2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FraReguaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("fraRegua")?;
        let name = ui.free_name_in(parent, "fraRegua");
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

    /// Os componentes de uma instância do fraRegua (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FraReguaComponents> {
        ui.form_components(root)
    }

    /// O fraRegua aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio fraRegua, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FraRegua> {
        ui.form_instance(ui.find_path("fraRegua")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FraRegua> {
        let form = ui.find_path("fraRegua")?;
        ui.form_instance_mut(form)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlRegua" => Some(self.pnlRegua),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }
}
