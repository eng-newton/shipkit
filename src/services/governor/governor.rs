use axum::body::Body;
use governor::{
    clock::QuantaInstant,
    middleware::NoOpMiddleware,
};
use std::sync::Arc;
use tower_governor::{
    governor::GovernorConfigBuilder,
    key_extractor::PeerIpKeyExtractor,
    GovernorLayer,
};

/// Shared type for our application's rate-limiting layer.
type AppGovernorLayer = GovernorLayer<
    PeerIpKeyExtractor,
    NoOpMiddleware<QuantaInstant>,
    Body,
>;

/// Creates a rate-limiting layer with custom limits.
pub fn get_governor_layer(
    per_second: u64,
    burst_size: u32,
) -> AppGovernorLayer {
    let config = GovernorConfigBuilder::default()
        .per_second(per_second)
        .burst_size(burst_size)
        .key_extractor(PeerIpKeyExtractor)
        .finish()
        .unwrap();

    GovernorLayer::new(Arc::new(config))
}

/// Strict limit for sensitive routes.
pub fn strict_limit() -> AppGovernorLayer {
    get_governor_layer(1, 2)
}

/// Relaxed limit for general public endpoints.
pub fn relaxed_limit() -> AppGovernorLayer {
    get_governor_layer(10, 30)
}