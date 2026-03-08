use actix_cors::Cors;
use actix_web::{middleware, web, App, HttpServer};
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod db;
mod handlers;
mod middleware;
mod models;
mod services;
mod tasks;
mod utils;

use config::AppConfig;
use db::setup_database;
use handlers::{auth, mysite, option, source, tmdb, ws};
use middleware::auth::AuthMiddleware;
use tasks::scheduler::setup_scheduler;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "harvest_rs=debug,actix_web=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = AppConfig::from_env();
    info!("Loaded configuration: {:?}", config);

    // Setup database connection
    let db_pool = setup_database(&config.database_url).await;
    info!("Database connection established");

    // Setup Redis connection
    let redis_client = redis::Client::open(config.redis_url.clone())
        .expect("Failed to create Redis client");
    let redis_pool = redis_client
        .get_connection_manager()
        .await
        .expect("Failed to connect to Redis");
    info!("Redis connection established");

    // Setup background task scheduler
    let scheduler = setup_scheduler(db_pool.clone(), redis_pool.clone()).await;
    scheduler.start().await.expect("Failed to start scheduler");
    info!("Task scheduler started");

    let host = config.host.clone();
    let port = config.port;

    info!("Starting server at {}:{}", host, port);

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .app_data(web::Data::new(config.clone()))
            .app_data(web::Data::new(db_pool.clone()))
            .app_data(web::Data::new(redis_pool.clone()))
            .wrap(cors)
            .wrap(middleware::Logger::default())
            // WebSocket route
            .service(ws::ws_route)
            // API routes
            .service(
                web::scope("/api/v1")
                    // Auth routes (no authentication required)
                    .service(
                        web::scope("/auth")
                            .route("/login", web::post().to(auth::login))
                            .route("/register", web::post().to(auth::register))
                            .route("/refresh", web::post().to(auth::refresh_token)),
                    )
                    // Protected routes
                    .wrap(AuthMiddleware)
                    .service(
                        web::scope("/mysite")
                            .route("", web::get().to(mysite::list_sites))
                            .route("", web::post().to(mysite::create_site))
                            .route("/{id}", web::get().to(mysite::get_site))
                            .route("/{id}", web::put().to(mysite::update_site))
                            .route("/{id}", web::delete().to(mysite::delete_site))
                            .route("/{id}/sign", web::post().to(mysite::sign_in))
                            .route("/{id}/info", web::post().to(mysite::get_site_info))
                            .route("/search", web::post().to(mysite::search_torrents))
                            .route("/sort", web::post().to(mysite::sort_sites)),
                    )
                    .service(
                        web::scope("/option")
                            .route("/downloader", web::get().to(option::list_downloaders))
                            .route("/downloader", web::post().to(option::create_downloader))
                            .route("/downloader/{id}", web::put().to(option::update_downloader))
                            .route("/downloader/{id}", web::delete().to(option::delete_downloader))
                            .route("/task", web::get().to(option::list_tasks))
                            .route("/task", web::post().to(option::create_task))
                            .route("/task/{id}", web::delete().to(option::delete_task)),
                    )
                    .service(
                        web::scope("/tmdb")
                            .route("/search", web::get().to(tmdb::search))
                            .route("/movie/{id}", web::get().to(tmdb::get_movie))
                            .route("/tv/{id}", web::get().to(tmdb::get_tv)),
                    )
                    .service(
                        web::scope("/source")
                            .route("/rss", web::post().to(source::parse_rss))
                            .route("/torrent", web::post().to(source::download_torrent)),
                    ),
            )
            // Health check
            .route("/health", web::get().to(|| async { "OK" }))
    })
    .bind((host, port))?
    .run()
    .await
}
