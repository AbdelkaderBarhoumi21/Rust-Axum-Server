use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

use crate::{Error, Result, ctx::Ctx};

#[derive(Clone, Deserialize, Serialize, Debug)]
pub struct Ticket {
    pub id: u64,
    pub cid: u64, // creator user_id
    pub title: String,
}

#[derive(Clone, Deserialize, Debug)]
pub struct TicketForCreate {
    pub title: String,
}

#[derive(Clone)]
pub struct ModelController {
    tickets_store: Arc<Mutex<Vec<Option<Ticket>>>>,
}

impl ModelController {
    pub fn new() -> Self {
        Self {
            tickets_store: Arc::default(),
        }
    }

    pub async fn create_ticket(&self, ctx: Ctx, ticket_fc: TicketForCreate) -> Result<Ticket> {
        //.lock() → on prend le verrou du Mutex pour accéder aux données internes.

        let mut store = self.tickets_store.lock().unwrap();
        let id = store.len() as u64;
        let ticket = Ticket {
            id,
            cid: ctx.user_id(),
            title: ticket_fc.title,
        };
        store.push(Some(ticket.clone()));
        Ok(ticket)
    }

    pub async fn list_tickets(&self, ctx: Ctx) -> Result<Vec<Ticket>> {
        let store = self.tickets_store.lock().unwrap();
        let tickets: Vec<Ticket> = store.iter().flatten().cloned().collect();
        Ok(tickets)
    }

    pub async fn delete_tickets(&self, id: u64, ctx: Ctx) -> Result<Ticket> {
        let mut store = self.tickets_store.lock().unwrap();
        let ticket = store.get_mut(id as usize).and_then(|t| t.take());
        ticket.ok_or(Error::TicketDeleteFailedIdNotFound { id })
    }
}
