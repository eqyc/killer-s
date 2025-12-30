//! API 层模块
//!
//! 提供 API 网关的管理接口。
//!
//! # 子模块
//! - [`grpc`] - gRPC 接口
//! - [`rest`] - REST 接口

/// gRPC 服务接口
pub mod grpc;

/// REST API 接口
pub mod rest;
