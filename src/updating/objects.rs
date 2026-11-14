use iced::{ Point, Task };

use crate::{
    Editor, Message, log, tilemap::layers::object_layer::{ ObjectLayer, TemplatedObject, TilemapObject }, utils::id::{ self, ID },
};

#[derive(Clone, Debug)]
pub enum ObjectEvent {
    SetActiveTemplate(ID),
    SetActiveTemplateIndex(usize),
    DeselectTemplates,

    InstantiateTemplate(ID, Point<i32>),

    AddObject(TilemapObject),
}

impl Editor {
    pub fn update_objects(&mut self, event: ObjectEvent) -> Task<Message> {
        match event {
            ObjectEvent::SetActiveTemplate(id) => {
                let world = self.world.borrow();
                let templates = world.obj_templates.borrow();

                if templates.contains(&id) {
                    self.obj_selection.selected_template = Some(id);
                }
            }
            ObjectEvent::SetActiveTemplateIndex(index) => {
                let world = self.world.borrow();
                let templates = world.obj_templates.borrow();

                let item = templates.get_obj_by_index(index);
                self.obj_selection.selected_template = Some(item.id);
            }
            ObjectEvent::DeselectTemplates => {
                self.obj_selection.selected_template = None;
            }

            ObjectEvent::InstantiateTemplate(id, position) => {
                let world = self.world.borrow();
                let obj_defs = world.obj_templates.borrow();

                if obj_defs.contains(&id) {
                    let obj = TilemapObject::Templated(TemplatedObject {
                        template_id: id,
                        id: id::unique(),
                        x: position.x,
                        y: position.y,
                    });

                    drop(obj_defs);
                    drop(world);

                    return self.update(Message::Object(ObjectEvent::AddObject(obj)));
                }
            }

            ObjectEvent::AddObject(object) => {
                if
                    let Some(selected_map) = self.map_selection.selected_map &&
                    let Some(selected_layer) = self.map_selection.selected_layer
                {
                    let mut world = self.world.borrow_mut();
                    let map = world.get_map_mut(selected_map).unwrap();

                    if
                        let Some(obj_layer) = map
                            .get_layer_mut(selected_layer)
                            .unwrap()
                            ._as_mut::<ObjectLayer>()
                    {
                        obj_layer.data.push(object);
						log!("Added object!");
						self.state_manager.save_state(&world);
                    }
                }
            }
        }

        Task::none()
    }
}
