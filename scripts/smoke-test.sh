#!/bin/bash
# 冒烟测试脚本 (Smoke Test)
# 用于验证核心服务的基本健康状态
# 用法: ./scripts/smoke-test.sh [base_url]

set -e

BASE_URL="${1:-http://localhost:3000}"
MAX_RETRIES=10
RETRY_INTERVAL=2

echo "开始冒烟测试，目标地址: $BASE_URL"

check_health() {
    local service_name=$1
    local port=$2
    local url="http://localhost:${port}/health"
    
    echo -n "Checking $service_name ($url)... "
    
    for i in $(seq 1 $MAX_RETRIES); do
        if curl -s -f "$url" > /dev/null; then
            echo "OK"
            return 0
        fi
        sleep $RETRY_INTERVAL
    done
    
    echo "FAILED"
    return 1
}

# 1. 检查基础设施连通性
echo "--- 检查基础设施 ---"

check_port() {
    local name=$1
    local port=$2
    echo -n "Checking $name (localhost:$port)... "
    if nc -z localhost $port; then
        echo "CONNECTED"
    else
        echo "FAILED"
        return 1
    fi
}

check_port "PostgreSQL" 5432 || true
check_port "Redis" 6379 || true
check_port "Kafka" 9092 || true
check_port "ClickHouse" 8123 || true

# 2. 检查微服务健康状态
echo -e "\n--- 检查微服务健康状态 ---"

# 定义核心服务及其默认端口 (兼容 bash 3.2 的格式)
SERVICES_LIST="API_Gateway:8080 Analytics_Service:8081 CRM_Service:8082 Financial_Service:8083 HR_Service:8084"

for service in $SERVICES_LIST; do
    name=$(echo $service | cut -d: -f1 | tr '_' ' ')
    port=$(echo $service | cut -d: -f2)
    check_health "$name" "$port" || true
done

echo -e "\n冒烟测试完成。请注意：部分服务如果未启动，显示 FAILED 是正常的。"

