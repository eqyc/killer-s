//! API 层模块
//!
//! 提供 MDG 服务的外部接口。
//!
//! # 支持的协议
//! - `grpc` - gRPC/Protobuf 接口（推荐用于服务间通信）
//! - `rest` - RESTful HTTP 接口（用于前端集成）

pub mod grpc;
pub mod rest;
