#!/bin/bash
set -e

# Colors
GREEN='\033[0;32m'
NC='\033[0m'

# Ensure we are in the script's directory (deploy/)
DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
PROJECT_ROOT="$(dirname "$DIR")"

echo -e "${GREEN}🚀 Starting Mullet Deployment...${NC}"

# 1. Build Frontend
echo -e "${GREEN}📦 Building Frontend Release Artifacts...${NC}"
cd "$PROJECT_ROOT/demo"
trunk build --release

# 2. Build Backend (Lambda)
echo -e "${GREEN}🦀 Building Backend Lambda...${NC}"
cd "$PROJECT_ROOT/backend"

if command -v cargo-lambda &> /dev/null; then
    # Build for ARM64 (AWS Lambda Graviton)
    cargo lambda build --release --arm64 --output-format zip
    
    # Move artifact to where Terraform expects it
    # cargo lambda builds to target/lambda/backend/bootstrap.zip
    # Terraform usually expects it in ../backend/target/lambda/backend/bootstrap.zip 
    # (If running from deploy/)
    # Let's double check main.tf, but assuming standard layout:
    # We don't need to move it if Terraform points to target/lambda/backend/bootstrap.zip
else
    echo "⚠️  cargo-lambda not found. Attempting basic build..."
    rustup target add aarch64-unknown-linux-gnu
    cargo build --release --target aarch64-unknown-linux-gnu
    
    mkdir -p target/lambda/backend
    cp target/aarch64-unknown-linux-gnu/release/backend target/lambda/backend/bootstrap
    cd target/lambda/backend
    zip bootstrap.zip bootstrap
fi

# 3. Deploy Infrastructure (Terraform)
echo -e "${GREEN}🏗️  Applying Terraform...${NC}"
cd "$DIR"

# Ensure Terraform is initialized
if [ ! -d ".terraform" ]; then
    terraform init
fi

# Apply changes (Uploads new Lambda zip if changed, syncs S3 bucket config)
terraform apply -auto-approve

# 4. Sync Frontend to S3 (Terraform doesn't sync content, usually)
echo -e "${GREEN}ℹ️  Reading Terraform outputs...${NC}"
BUCKET_NAME=$(terraform output -raw s3_bucket_name 2>/dev/null || echo "")
DIST_ID=$(terraform output -raw cloudfront_distribution_id 2>/dev/null || echo "")
URL=$(terraform output -raw cloudfront_url 2>/dev/null || echo "")
API_URL=$(terraform output -raw api_url 2>/dev/null || echo "N/A")

if [ -z "$BUCKET_NAME" ]; then
    echo "⚠️  Bucket name not found in outputs."
else
    echo -e "${GREEN}☁️  Syncing to S3 Bucket: $BUCKET_NAME${NC}"
    aws s3 sync "$PROJECT_ROOT/demo/dist" s3://$BUCKET_NAME --delete

    if [ ! -z "$DIST_ID" ]; then
        echo -e "${GREEN}🔄 Invalidating CloudFront Cache...${NC}"
        aws cloudfront create-invalidation --distribution-id "$DIST_ID" --paths "/*"
    fi
    
    echo -e "${GREEN}✅ Deployment Complete!${NC}"
    echo -e "🌍 Live at: https://$URL"
    echo -e "🔌 API Endpoint: $API_URL"
fi
