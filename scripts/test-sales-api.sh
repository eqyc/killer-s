#!/bin/bash
# Sales Service API 测试脚本

set -e

GRPC_HOST="localhost:50053"
TENANT_ID="tenant-001"
PROTO_PATH="proto"
PROTO_FILE="sales/v1/sales.proto"

echo "=== Sales Service API 测试 ==="
echo ""

# 检查 grpcurl 是否安装
if ! command -v grpcurl &> /dev/null; then
    echo "请先安装 grpcurl: brew install grpcurl"
    exit 1
fi

# 1. 健康检查
echo "1. 健康检查..."
curl -s http://localhost:8083/health && echo " ✓ HTTP 健康检查通过"
echo ""

# 2. 列出 gRPC 方法 (使用 proto 文件)
echo "2. 列出 gRPC 方法..."
grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE list killer.sales.v1.SalesService
echo ""

# 3. 创建销售订单
echo "3. 创建销售订单..."
ORDER_RESPONSE=$(grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE -plaintext -d "{
  \"tenant_id\": \"$TENANT_ID\",
  \"sales_organization\": \"1000\",
  \"distribution_channel\": \"10\",
  \"division\": \"00\",
  \"order_type\": \"SALES_ORDER_TYPE_STANDARD\",
  \"sold_to_party_id\": \"550e8400-e29b-41d4-a716-446655440000\",
  \"currency_code\": \"CNY\"
}" $GRPC_HOST killer.sales.v1.SalesService/CreateSalesOrder)

echo "$ORDER_RESPONSE"
ORDER_ID=$(echo "$ORDER_RESPONSE" | grep -o '"id": "[^"]*"' | head -1 | cut -d'"' -f4)
echo "订单ID: $ORDER_ID"
echo ""

# 4. 查询订单
if [ -n "$ORDER_ID" ]; then
    echo "4. 查询订单..."
    grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE -plaintext -d "{
      \"tenant_id\": \"$TENANT_ID\",
      \"id\": \"$ORDER_ID\"
    }" $GRPC_HOST killer.sales.v1.SalesService/GetSalesOrder
    echo ""
fi

# 5. 列出订单
echo "5. 列出订单..."
grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE -plaintext -d "{
  \"tenant_id\": \"$TENANT_ID\",
  \"pagination\": {\"page\": 1, \"page_size\": 10}
}" $GRPC_HOST killer.sales.v1.SalesService/ListSalesOrders
echo ""

# 6. 添加行项目
if [ -n "$ORDER_ID" ]; then
    echo "6. 添加行项目..."
    grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE -plaintext -d "{
      \"tenant_id\": \"$TENANT_ID\",
      \"order_id\": \"$ORDER_ID\",
      \"material_id\": \"550e8400-e29b-41d4-a716-446655440001\",
      \"quantity\": {\"value\": \"10\", \"unit\": \"EA\"},
      \"plant\": \"1000\"
    }" $GRPC_HOST killer.sales.v1.SalesService/AddSalesOrderItem
    echo ""
fi

# 7. 模拟定价
echo "7. 模拟定价..."
grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE -plaintext -d "{
  \"tenant_id\": \"$TENANT_ID\",
  \"items\": [{\"material_id\": \"550e8400-e29b-41d4-a716-446655440001\", \"quantity\": {\"value\": \"10\", \"unit\": \"EA\"}}],
  \"currency_code\": \"CNY\"
}" $GRPC_HOST killer.sales.v1.SalesService/SimulatePricing
echo ""

# 8. 创建报价单
echo "8. 创建报价单..."
grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE -plaintext -d "{
  \"tenant_id\": \"$TENANT_ID\",
  \"sales_organization\": \"1000\",
  \"distribution_channel\": \"10\",
  \"division\": \"00\",
  \"sold_to_party_id\": \"550e8400-e29b-41d4-a716-446655440000\",
  \"valid_from\": \"2025-01-01T00:00:00Z\",
  \"valid_to\": \"2025-12-31T23:59:59Z\",
  \"currency_code\": \"CNY\"
}" $GRPC_HOST killer.sales.v1.SalesService/CreateQuotation 2>&1 || true
echo ""

echo "=== 测试完成 ==="
