//! Fixtures for tests that run against PostgreSQL.

use sqlx::PgPool;
use uuid::Uuid;

pub async fn insert_user(pool: &PgPool) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO identity.users (id, device_id_hash) VALUES (gen_random_uuid(), gen_random_uuid()::text) RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

pub async fn insert_space(pool: &PgPool, owner: Uuid, latitude: f64, longitude: f64) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO activity.spaces (name, description, visibility, latitude, longitude, radius_meters, created_by) VALUES ('Room', 'Test room', 'public', $1, $2, 100, $3) RETURNING id",
    )
    .bind(latitude)
    .bind(longitude)
    .bind(owner)
    .fetch_one(pool)
    .await
    .unwrap()
}

pub async fn insert_session(pool: &PgPool, user: Uuid, space: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO activity.sessions (user_id, space_id, anonymous_id, expires_at, status) VALUES ($1, $2, 'tester', now() + interval '1 hour', 'active') RETURNING id",
    )
    .bind(user)
    .bind(space)
    .fetch_one(pool)
    .await
    .unwrap()
}
