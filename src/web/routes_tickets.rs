use axum::{
    Json, Router,
    extract::{FromRef, Path, State},
    routing::{delete, get, post},
};

use crate::{
    Result,
    ctx::Ctx,
    model::{ModelController, Ticket, TicketForCreate},
};
#[derive(Clone, FromRef)]
struct AppState {
    mc: ModelController,
}

pub fn routes(mc: ModelController) -> Router {
    // let app_state = AppState { mc };
    Router::new()
        .route("/tickets", post(create_ticket))
        .route("/tickets", get(list_tickets))
        .route("/tickets/:id", delete(delete_ticket))
        .with_state(mc) // <-- corrige ici
}
async fn create_ticket(
    ctx: Ctx,
    State(mc): State<ModelController>,
    Json(ticket_fc): Json<TicketForCreate>,
) -> Result<Json<Ticket>> {
    println!("->> {:12} - create_ticket", "HANDLER");
    let ticket = mc.create_ticket(ctx, ticket_fc).await?;
    Ok(Json(ticket))
}

async fn list_tickets(ctx: Ctx, State(mc): State<ModelController>) -> Result<Json<Vec<Ticket>>> {
    println!("->> {:12} - list_ticket", "HANDLER");
    let tickets: Vec<Ticket> = mc.list_tickets(ctx).await?;
    Ok(Json(tickets))
}

async fn delete_ticket(
    ctx: Ctx,
    State(mc): State<ModelController>,
    Path(id): Path<u64>,
) -> Result<Json<Ticket>> {
    println!("->> {:12} - list_ticket", "HANDLER");
    let ticket = mc.delete_tickets(id, ctx).await?;

    Ok(Json(ticket))
}
