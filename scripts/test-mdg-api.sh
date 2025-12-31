#!/bin/bash
# MDG Service API 测试脚本

set -e

GRPC_HOST="localhost:50052"
TENANT_ID="tenant-001"
PROTO_PATH="proto"
PROTO_FILE="mdg/v1/mdg.proto"
SERVICE="killer.mdg.v1.MasterDataService"

echo "=== MDG Service API 测试 ==="
echo ""

# 检查 grpcurl 是否安装
if ! command -v grpcurl &> /dev/null; then
    echo "请先安装 grpcurl: brew install grpcurl"
    exit 1
fi

# 1. 健康检查
echo "1. 健康检查..."
curl -s http://localhost:8082/health && echo " ✓ HTTP 健康检查通过"
echo ""

# 2. 列出 gRPC 方法
echo "2. 列出 gRPC 方法..."
grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE list $SERVICE
echo ""

# 3. 创建业务伙伴 (客户 - 组织)
echo "3. 创建业务伙伴 (客户)..."
BP_RESPONSE=$(grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE -plaintext -d "{
  \"tenant_id\": \"$TENANT_ID\",
  \"category\": \"BUSINESS_PARTNER_CATEGORY_ORGANIZATION\",
  \"organization\": {
    \"legal_name\": \"测试客户公司\",
    \"trading_name\": \"Test Customer Co.\",
    \"legal_form\": \"有限公司\",
    \"registration_number\": \"91310000MA1FL8XQ30\"
  },
  \"initial_roles\": [\"BUSINESS_PARTNER_ROLE_TYPE_CUSTOMER\"],
  \"addresses\": [{
    \"type\": \"ADDRESS_TYPE_REGISTERED\",
    \"country_code\": \"CN\",
    \"region\": \"上海市\",
    \"city\": \"上海\",
    \"street\": \"张江高科技园区\",
    \"house_number\": \"100号\",
    \"postal_code\": \"201203\",
    \"is_default\": true
  }],
  \"industry_code\": \"IT\"
}" $GRPC_HOST $SERVICE/CreateBusinessPartner)

echo "$BP_RESPONSE"
BP_ID=$(echo "$BP_RESPONSE" | grep -o '"id": "[^"]*"' | head -1 | cut -d'"' -f4)
echo "业务伙伴ID: $BP_ID"
echo ""

# 4. 查询业务伙伴
if [ -n "$BP_ID" ]; then
    echo "4. 查询业务伙伴..."
    grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE -plaintext -d "{
      \"tenant_id\": \"$TENANT_ID\",
      \"id\": \"$BP_ID\"
    }" $GRPC_HOST $SERVICE/GetBusinessPartner
    echo ""
fi

# 5. 列出业务伙伴
echo "5. 列出业务伙伴..."
grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE -plaintext -d "{
  \"tenant_id\": \"$TENANT_ID\",
  \"pagination\": {\"page\": 1, \"page_size\": 10}
}" $GRPC_HOST $SERVICE/ListBusinessPartners
echo ""

# 6. 搜索业务伙伴
echo "6. 搜索业务伙伴..."
grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE -plaintext -d "{
  \"tenant_id\": \"$TENANT_ID\",
  \"query\": \"测试\"
}" $GRPC_HOST $SERVICE/SearchBusinessPartners
echo ""

# 7. 创建供应商
echo "7. 创建业务伙伴 (供应商)..."
VENDOR_RESPONSE=$(grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE -plaintext -d "{
  \"tenant_id\": \"$TENANT_ID\",
  \"category\": \"BUSINESS_PARTNER_CATEGORY_ORGANIZATION\",
  \"organization\": {
    \"legal_name\": \"测试供应商公司\",
    \"trading_name\": \"Test Vendor Co.\",
    \"legal_form\": \"有限公司\",
    \"registration_number\": \"91440300MA5EQXXX00\"
  },
  \"initial_roles\": [\"BUSINESS_PARTNER_ROLE_TYPE_VENDOR\"],
  \"addresses\": [{
    \"type\": \"ADDRESS_TYPE_REGISTERED\",
    \"country_code\": \"CN\",
    \"region\": \"广东省\",
    \"city\": \"深圳\",
    \"street\": \"科技园\",
    \"house_number\": \"200号\",
    \"postal_code\": \"518000\",
    \"is_default\": true
  }]
}" $GRPC_HOST $SERVICE/CreateBusinessPartner)

echo "$VENDOR_RESPONSE"
VENDOR_ID=$(echo "$VENDOR_RESPONSE" | grep -o '"id": "[^"]*"' | head -1 | cut -d'"' -f4)
echo "供应商ID: $VENDOR_ID"
echo ""

# 8. 创建个人业务伙伴
echo "8. 创建业务伙伴 (个人)..."
PERSON_RESPONSE=$(grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE -plaintext -d "{
  \"tenant_id\": \"$TENANT_ID\",
  \"category\": \"BUSINESS_PARTNER_CATEGORY_PERSON\",
  \"person\": {
    \"title\": \"Mr\",
    \"first_name\": \"张\",
    \"last_name\": \"三\",
    \"full_name\": \"张三\"
  },
  \"initial_roles\": [\"BUSINESS_PARTNER_ROLE_TYPE_CONTACT_PERSON\"],
  \"addresses\": [{
    \"type\": \"ADDRESS_TYPE_CORRESPONDENCE\",
    \"country_code\": \"CN\",
    \"region\": \"北京市\",
    \"city\": \"北京\",
    \"street\": \"中关村大街\",
    \"house_number\": \"1号\",
    \"postal_code\": \"100080\",
    \"is_default\": true
  }]
}" $GRPC_HOST $SERVICE/CreateBusinessPartner)

echo "$PERSON_RESPONSE"
echo ""

# 9. 添加银行账户
if [ -n "$BP_ID" ]; then
    echo "9. 添加银行账户..."
    grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE -plaintext -d "{
      \"tenant_id\": \"$TENANT_ID\",
      \"business_partner_id\": \"$BP_ID\",
      \"bank_account\": {
        \"country_code\": \"CN\",
        \"bank_key\": \"ICBC\",
        \"bank_name\": \"中国工商银行\",
        \"account_number\": \"6222021234567890123\",
        \"account_holder\": \"测试客户公司\",
        \"currency_code\": \"CNY\",
        \"is_default\": true
      }
    }" $GRPC_HOST $SERVICE/AddBusinessPartnerBankAccount 2>&1 || true
    echo ""
fi

# 10. 添加角色
if [ -n "$BP_ID" ]; then
    echo "10. 添加供应商角色..."
    grpcurl -import-path $PROTO_PATH -proto $PROTO_FILE -plaintext -d "{
      \"tenant_id\": \"$TENANT_ID\",
      \"business_partner_id\": \"$BP_ID\",
      \"role\": \"BUSINESS_PARTNER_ROLE_TYPE_VENDOR\"
    }" $GRPC_HOST $SERVICE/AddBusinessPartnerRole 2>&1 || true
    echo ""
fi

echo "=== 测试完成 ==="
