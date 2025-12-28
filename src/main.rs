use axum::{
    extract::Path,
    extract::Query,
    http::StatusCode,
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{postgres::PgPoolOptions, Error};

#[tokio::main]
async fn main() {
    // initialize tracing
    tracing_subscriber::fmt::init();

    // build our application with a route
    let app = Router::new()
        // `GET /` goes to `root`
        .route("/list", get(list_user))
        // `POST /users` goes to `create_user`
        .route("/users", post(create_user))
        .route("/users/:user_id", delete(delete_user));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}

// basic handler that responds with a static string
async fn delete_user(Path(user_id): Path<i32>) {
    let temp_delete_userinfo = delete_userinfo(user_id).await;
       match temp_delete_userinfo {
        Ok(0) => println!("------>not exist"),
        Ok(_) => println!("------>delete successfully"),
        Err(e) => println!("------>error: {:?}", e),
    } 

}

async fn delete_userinfo(user_id: i32) -> Result<u64, sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect("postgres://postgres:123456@localhost:5432/postgres")
        .await?;
    let sql = "DELETE FROM public.user WHERE id = $1;";
    let delete_user_info = sqlx::query(sql).bind(user_id).execute(&pool).await?;

    Ok(delete_user_info.rows_affected())
}

async fn list_user(pagination: Query<Pagination>) -> Json<Value> {
    let page = pagination.clone();
    let page_num = page.page;
    let per_page = page.per_page;
    let ret = Pagination {
        page: page_num,
        per_page: per_page,
    };
    println!("----->>>>{:?}", ret);
    let users = get_user(&page).await.unwrap();
    Json(json!(users))
}

async fn create_user(
    // this argument tells axum to parse the request body
    // as JSON into a `CreateUser` type
    Json(payload): Json<CreateUser>,
) -> (StatusCode, Json<User>) {
    let username = &payload.username;
    let empty_user = User {
        id: 0,
        username: username.clone(),
    };
    let user_id = store_user_info(&payload).await;
    if user_id.is_err() {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(empty_user));
    }

    let user = User {
        id: user_id.unwrap(),
        username: username.clone(),
    };

    // insert your application logic here
    // this will be converted into a JSON response
    // with a status code of `201 Created`
    (StatusCode::CREATED, Json(user))
}

// the input to our `create_user` handler
#[derive(Deserialize)]
struct CreateUser {
    username: String,
}

// the output to our `create_user` handler

#[derive(Deserialize, Clone, Debug)]
struct Pagination {
    page: i32,
    per_page: i32,
}

// the output to our `root` handler

#[derive(sqlx::FromRow, Serialize)]
struct User {
    id: i32,
    username: String,
}

async fn store_user_info(user: &CreateUser) -> Result<i32, Error> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect("postgres://postgres:123456@localhost:5432/postgres")
        .await?;
    let name = user.username.clone();
    let sql = r#"INSERT INTO public.user(name) VALUES ($1) RETURNING id;"#;
    let id: i32 = sqlx::query_scalar(sql).bind(name).fetch_one(&pool).await?;
    Ok(id)
}
//async fn get_user_username(user: &GetUser) -> Result<String, Error> {}
async fn get_user(pagination: &Pagination) -> Result<Vec<User>, sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect("postgres://postgres:123456@localhost:5432/postgres")
        .await?;
    let user_first_id = pagination.page.clone();
    let user_last_id = pagination.per_page.clone();
    let sql = "SELECT id , name as username FROM public.user LIMIT $1 OFFSET $2 ;";
    let choosed_user: Vec<User> = sqlx::query_as(sql).bind(user_last_id).bind(user_first_id).fetch_all(&pool).await?;
    Ok(choosed_user)
}
