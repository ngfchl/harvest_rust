use tokio_cron_scheduler::{Job, JobScheduler};
use sea_orm::DatabaseConnection;
use redis::aio::ConnectionManager;

pub async fn setup_scheduler(
    db: DatabaseConnection,
    redis: ConnectionManager,
) -> JobScheduler {
    let scheduler = JobScheduler::new().await.expect("Failed to create scheduler");

    // Add sign-in job (runs at 8 AM daily)
    let db_clone = db.clone();
    let job = Job::new_async("0 0 8 * * *", move |_uuid, _l| {
        let db = db_clone.clone();
        async move {
            tracing::info!("Running scheduled sign-in task");
            // TODO: Implement sign-in task
            // This should:
            // 1. Get all sites with sign_in = true
            // 2. For each site, run the sign-in spider
            // 3. Update sign_info in database
        }
    }).expect("Failed to create sign-in job");
    scheduler.add(job).await.expect("Failed to add sign-in job");

    // Add info fetch job (runs every 6 hours)
    let db_clone = db.clone();
    let job = Job::new_async("0 0 */6 * * *", move |_uuid, _l| {
        let db = db_clone.clone();
        async move {
            tracing::info!("Running scheduled info fetch task");
            // TODO: Implement info fetch task
            // This should:
            // 1. Get all sites with get_info = true
            // 2. For each site, fetch user stats
            // 3. Update status in database
        }
    }).expect("Failed to create info fetch job");
    scheduler.add(job).await.expect("Failed to add info fetch job");

    // Add brush free job (runs every 30 minutes)
    let db_clone = db.clone();
    let job = Job::new_async("0 */30 * * * *", move |_uuid, _l| {
        let db = db_clone.clone();
        async move {
            tracing::info!("Running scheduled brush free task");
            // TODO: Implement brush free task
            // This should:
            // 1. Get all sites with brush_free = true
            // 2. For each site, fetch free torrents
            // 3. Filter by rules
            // 4. Add to downloader
        }
    }).expect("Failed to create brush free job");
    scheduler.add(job).await.expect("Failed to add brush free job");

    // Add RSS brush job (runs every 15 minutes)
    let db_clone = db.clone();
    let job = Job::new_async("0 */15 * * * *", move |_uuid, _l| {
        let db = db_clone.clone();
        async move {
            tracing::info!("Running scheduled RSS brush task");
            // TODO: Implement RSS brush task
            // This should:
            // 1. Get all sites with brush_rss = true
            // 2. Parse RSS feeds
            // 3. Filter by rules
            // 4. Add to downloader
        }
    }).expect("Failed to create RSS brush job");
    scheduler.add(job).await.expect("Failed to add RSS brush job");

    scheduler
}
