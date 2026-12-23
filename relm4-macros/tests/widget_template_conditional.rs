use relm4::{ComponentParts, ComponentSender, SimpleComponent, WidgetTemplate, gtk};

#[relm4_macros::widget_template(pub)]
impl WidgetTemplate for CustomFrame {
    view! {
        gtk::Frame {
            #[name = "label"]
            gtk::Label {}
        }
    }
}

pub struct App(Option<u8>);

#[relm4_macros::component(pub)]
impl SimpleComponent for App {
    type Init = Option<u8>;
    type Input = ();
    type Output = ();

    view! {
        gtk::Window {
            gtk::Box {
                // Make sure that template children can use variables from patterns
                if let Some(value) = &model.0 {
                    #[template]
                    CustomFrame {
                        #[template_child]
                        label {
                            #[watch]
                            set_label: &value.to_string(),
                        }
                    }
                } else {
                    gtk::Box {}
                },

                match &model.0 {
                    Some(value) => {
                        #[template]
                        CustomFrame {
                            #[template_child]
                            label {
                                #[track = "*value > 0"]
                                set_label: &value.to_string(),
                            }
                        }
                    }
                    None => gtk::Box {},
                },
            }
        }
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = Self(init);
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }
}
