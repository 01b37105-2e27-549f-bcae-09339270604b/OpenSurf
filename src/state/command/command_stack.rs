use crate::{
    state::{app::AppData, command::Command},
    ui::status_bar::Message,
};

pub struct CommandStack {
    undo: Vec<Box<dyn Command>>,
    redo: Vec<Box<dyn Command>>,
}

impl Default for CommandStack {
    fn default() -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }
}

impl CommandStack {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn execute(
        &mut self,
        mut command: Box<dyn Command>,
        data: &mut AppData,
    ) -> Option<Message> {
        let message = command.apply(data);
        self.undo.push(command);
        self.redo.clear();
        message
    }

    pub fn undo(&mut self, data: &mut AppData) -> Option<Message> {
        if let Some(mut command) = self.undo.pop() {
            let message = command.undo(data);
            self.redo.push(command);
            return message;
        }
        Some(Message::info("Nothing to undo"))
    }

    pub fn redo(&mut self, data: &mut AppData) -> Option<Message> {
        if let Some(mut command) = self.redo.pop() {
            let message = command.apply(data);
            self.undo.push(command);
            return message;
        }
        Some(Message::info("Nothing to redo"))
    }
}
