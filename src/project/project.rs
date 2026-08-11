use crate::project::{Document, DocumentId};

pub struct Project {
    documents: Vec<Document>,
}

impl Project {
    pub fn add_document(&mut self, document: Document) {
        self.documents.push(document);
    }

    pub fn remove_document(&mut self, id: DocumentId) -> Option<Document> {
        let index = self.documents.iter().position(|d| d.id() == id)?;

        Some(self.documents.remove(index))
    }

    pub fn document(&self, id: DocumentId) -> Option<&Document> {
        self.documents.iter().find(|d| d.id() == id)
    }

    pub fn document_mut(&mut self, id: DocumentId) -> Option<&mut Document> {
        self.documents.iter_mut().find(|d| d.id() == id)
    }

    pub fn documents(&self) -> &[Document] {
        &self.documents
    }
}
