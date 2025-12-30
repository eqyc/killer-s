//! API 层模块
//!
//! 提供分析服务的外部接口。
//!
//! # 子模块
//! - [`grpc`] - gRPC 接口，用于服务间通信
//! - [`rest`] - REST 接口，用于前端集成

/// gRPC 服务接口
pub mod grpc;

/// REST API 接口
pub mod rest;
