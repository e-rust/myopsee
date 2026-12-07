
/// O form frmPrincipal: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPrincipal {
    pub form: Form,
    pub frInicio: Frame,
    pub frServidores: Frame,
    pub frServidor: Frame,
    pub frParametros: Frame,
    pub frCameras: Frame,
    pub frCamera: Frame,
    pub frDias: Frame,
    pub frPlayer: Frame,
    pub frEventos: Frame,
    pub frCamerasServ: Frame,
    pub frCameraServ: Frame,
    pub frDeteccao: Frame,
    pub eiMouse: EventInterceptor,
    pub data: super::principal::Data,
}

/// Os componentes do frmPrincipal sem o estado, para o código fora dos handlers
/// (`FrmPrincipal::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPrincipalComponents {
    pub form: Form,
    pub frInicio: Frame,
    pub frServidores: Frame,
    pub frServidor: Frame,
    pub frParametros: Frame,
    pub frCameras: Frame,
    pub frCamera: Frame,
    pub frDias: Frame,
    pub frPlayer: Frame,
    pub frEventos: Frame,
    pub frCamerasServ: Frame,
    pub frCameraServ: Frame,
    pub frDeteccao: Frame,
    pub eiMouse: EventInterceptor,
}

impl std::ops::Deref for FrmPrincipal {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPrincipal {
    /// Monta a instância de um frmPrincipal recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            frInicio: Frame { id: handles::resolve(ui, root, "frInicio", "Frame", &mut problems) },
            frServidores: Frame { id: handles::resolve(ui, root, "frServidores", "Frame", &mut problems) },
            frServidor: Frame { id: handles::resolve(ui, root, "frServidor", "Frame", &mut problems) },
            frParametros: Frame { id: handles::resolve(ui, root, "frParametros", "Frame", &mut problems) },
            frCameras: Frame { id: handles::resolve(ui, root, "frCameras", "Frame", &mut problems) },
            frCamera: Frame { id: handles::resolve(ui, root, "frCamera", "Frame", &mut problems) },
            frDias: Frame { id: handles::resolve(ui, root, "frDias", "Frame", &mut problems) },
            frPlayer: Frame { id: handles::resolve(ui, root, "frPlayer", "Frame", &mut problems) },
            frEventos: Frame { id: handles::resolve(ui, root, "frEventos", "Frame", &mut problems) },
            frCamerasServ: Frame { id: handles::resolve(ui, root, "frCamerasServ", "Frame", &mut problems) },
            frCameraServ: Frame { id: handles::resolve(ui, root, "frCameraServ", "Frame", &mut problems) },
            frDeteccao: Frame { id: handles::resolve(ui, root, "frDeteccao", "Frame", &mut problems) },
            eiMouse: EventInterceptor { id: handles::resolve(ui, root, "eiMouse", "EventInterceptor", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPrincipal não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPrincipalComponents {
            form: instance.form,
            frInicio: instance.frInicio,
            frServidores: instance.frServidores,
            frServidor: instance.frServidor,
            frParametros: instance.frParametros,
            frCameras: instance.frCameras,
            frCamera: instance.frCamera,
            frDias: instance.frDias,
            frPlayer: instance.frPlayer,
            frEventos: instance.frEventos,
            frCamerasServ: instance.frCamerasServ,
            frCameraServ: instance.frCameraServ,
            frDeteccao: instance.frDeteccao,
            eiMouse: instance.eiMouse,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPrincipal aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPrincipal chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPrincipalComponents> {
        ui.form_components(ui.find_path("frmPrincipal")?)
    }

    /// Cria o frmPrincipal (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPrincipal")
    }

    /// Cria mais um frmPrincipal dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPrincipal`, `frmPrincipal2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPrincipalComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPrincipal")?;
        let name = ui.free_name_in(parent, "frmPrincipal");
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

    /// Os componentes de uma instância do frmPrincipal (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPrincipalComponents> {
        ui.form_components(root)
    }

    /// O frmPrincipal aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPrincipal, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPrincipal> {
        ui.form_instance(ui.find_path("frmPrincipal")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPrincipal> {
        let form = ui.find_path("frmPrincipal")?;
        ui.form_instance_mut(form)
    }

    /// O EventInterceptor deste form com o nome (`None` se não há um EventInterceptor com ele).
    pub fn find_event_interceptor(&self, name: &str) -> Option<EventInterceptor> {
        match name {
            "eiMouse" => Some(self.eiMouse),
            _ => None,
        }
    }

    /// O EventInterceptor que disparou o evento (`None` se o `sender` não é um EventInterceptor deste form).
    pub fn sender_as_event_interceptor(&self, ui: &Ui, sender: ComponentId) -> Option<EventInterceptor> {
        self.find_event_interceptor(ui.name(sender)?)
    }

    /// O Frame deste form com o nome (`None` se não há um Frame com ele).
    pub fn find_frame(&self, name: &str) -> Option<Frame> {
        match name {
            "frInicio" => Some(self.frInicio),
            "frServidores" => Some(self.frServidores),
            "frServidor" => Some(self.frServidor),
            "frParametros" => Some(self.frParametros),
            "frCameras" => Some(self.frCameras),
            "frCamera" => Some(self.frCamera),
            "frDias" => Some(self.frDias),
            "frPlayer" => Some(self.frPlayer),
            "frEventos" => Some(self.frEventos),
            "frCamerasServ" => Some(self.frCamerasServ),
            "frCameraServ" => Some(self.frCameraServ),
            "frDeteccao" => Some(self.frDeteccao),
            _ => None,
        }
    }

    /// O Frame que disparou o evento (`None` se o `sender` não é um Frame deste form).
    pub fn sender_as_frame(&self, ui: &Ui, sender: ComponentId) -> Option<Frame> {
        self.find_frame(ui.name(sender)?)
    }
}
