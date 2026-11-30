//! Where data comes from: the REST client, the data sources over it and
//! the cache, and the repositories that combine them for the view models.

pub mod local;
pub mod remote;
pub mod repository;
pub mod rest_client;
