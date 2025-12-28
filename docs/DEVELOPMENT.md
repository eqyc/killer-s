# 🛠️ 开发者完全手册 (Developer Handbook)

本文档是 Killer ERP 项目的**唯一**开发指南，涵盖环境搭建、服务启动、测试、迁移和代码规范。

---

## 1. ⚡ 快速开始 (Quick Start)

### 环境要求
*   **Docker & Docker Compose**: 必须安装并运行。
*   **Rust**: 1.75+ (建议使用 `rustup`).
*   **Make**: 自动化任务入口。

### 一键启动
```bash
# 1. 初始化配置 (复制 .env)
make setup

# 2. 启动基础设施 (Postgres, Redis, Clickhouse 等)
make dev

# 3. 运行数据库迁移
make db-migrate

# 4. 运行所有测试
make test

# 5. 启动 API Gateway (入口)
make run-gateway
```

---

## 2. 📦 服务管理 (Services)

所有服务位于 `services/` 目录。

| 命令 | 说明 |
| :--- | :--- |
| `make list-services` | 列出所有可用服务名 |
| `make run-service SERVICE=xxx` | 启动特定服务 (如 `crm-service`) |
| `make logs` | 查看所有 Docker 日志 |

---

## 3. 🗄️ 数据库迁移 (Migrations)

迁移脚本位于各服务的 `migrations/` 目录下。

*   **创建迁移**: `make db-new-migration NAME=create_user_table SERVICE=crm-service` (需确认工具支持)
*   **运行迁移**: `make db-migrate` (应用所有挂起的 SQL)
*   **重置数据**: `make db-reset` (⚠️ 危险：清空数据库)

---

## 4. 🧪 测试策略 (Testing)

我们采用四层测试金字塔：

1.  **单元测试 (Unit)**: `cargo test --bin <service> --lib`
    *   *位置*: `services/<service>/src/` 或 `tests/unit/`
2.  **集成测试 (Integration)**: `cargo test --test integration_tests`
    *   *位置*: `services/<service>/tests/integration/`
3.  **契约测试 (Contract)**: 验证 Protobuf 兼容性。
    *   *位置*: `services/<service>/tests/contract/`
4.  **E2E 测试**: 全链路测试。

**运行所有测试**: `make test-all`

---

## 5. 📡 接口定义 (gRPC & Protobuf)

所有接口定义在 `services/<service>/proto/`。

1.  修改 `.proto` 文件。
2.  运行 `make proto` 或 `cargo run --bin proto-gen` 生成 Rust 代码。
3.  **禁止**修改生成的 `.rs` 文件。

---

## 6. 🚀 部署与运维 (Ops)

*   **Docker**: `docker-compose.yml` 定义了所有基础设施。
*   **CI/CD**: GitHub Actions 配置文件位于 `.github/workflows/`。
*   **监控**: `make grafana` (localhost:3000), `make prometheus` (localhost:9090).

---

## 9. 灰度发布与回滚预案 (Gray Release & Rollback)

为确保生产环境稳定性，所有重大变更需遵循以下灰度与回滚策略。

### 9.1 灰度发布 (Canary Release)
我们使用 Kubernetes Ingress Controller (如 Nginx 或 Istio) 的流量权重功能进行灰度发布。

1.  **部署 Canary 版本**:
    使用 Helm 部署新版本，但在 `values.yaml` 中设置独立的标识（如 `track: canary`）。
    ```bash
    helm upgrade --install erp-service-canary ./charts/erp-service \
      --set image.tag=v2.0.0-rc1 \
      --set ingress.canary.enabled=true \
      --set ingress.canary.weight=5
    ```

2.  **流量切分**:
    初始配置将 5% 的流量导向 Canary 版本。观察 Metrics (错误率、延迟) 和 Logs。
    
3.  **逐步提升**:
    如果 15分钟内无异常，提升权重至 20% -> 50% -> 100%。

### 9.2 回滚预案 (Rollback Plan)
一旦发现严重故障（如错误率飙升 > 1% 或 核心业务流程中断），立即执行回滚。

1.  **切断 Canary 流量**:
    最快的方式是将 Canary Ingress 权重置为 0。
    ```bash
    kubectl patch ingress erp-service-canary -p '{"metadata":{"annotations":{"nginx.ingress.kubernetes.io/canary-weight": "0"}}}'
    ```

2.  **Helm 回滚**:
    如果全量发布后发现问题，使用 Helm 回滚到上一个稳定版本。
    ```bash
    helm rollback erp-service [REVISION]
    ```

3.  **数据回滚**:
    *注意：涉及数据库 Schema 变更的回滚需极度谨慎。*
    *   **向前兼容**: 推荐数据库变更始终向前兼容（如只增列，不删列）。
    *   **Down Migration**: 如果必须回滚 Schema，使用 `sqlx migrate revert`，但需确保无数据丢失风险。

### 9.3 熔断与降级
服务内部集成了 `tower` 中间件，配置了自动熔断机制。
*   当错误率超过阈值（默认 25%）时，断路器打开，直接拒绝请求以保护下游。
*   客户端（API Gateway）应处理 `503 Service Unavailable` 并返回友好的降级响应。


---
*Last Updated: 2025-12-27*
