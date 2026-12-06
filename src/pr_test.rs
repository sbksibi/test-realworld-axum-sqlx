use actix_web::{get, web, HttpResponse, Responder};
use sqlx::PgPool;

#[derive(serde::Deserialize)]
pub struct Search { term: String }

#[get("/products/search")]
pub async fn search(pool: web::Data<PgPool>, query: web::Query<Search>) -> impl Responder {
    let sql = format!("SELECT id, name FROM products WHERE name LIKE '%{}%'", query.term);
    let rows = sqlx::query(&sql).fetch_all(pool.get_ref()).await;
    HttpResponse::Ok().body(format!("{}", rows.map(|r| r.len()).unwrap_or(0)))
}
