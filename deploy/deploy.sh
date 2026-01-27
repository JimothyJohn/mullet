#!/bin/bash
set -e

# Colors
GREEN='\033[0;32m'
NC='\033[0m'

echo -e "${GREEN}🚀 Starting Mullet Deployment...${NC}"

# 1. Build
echo -e "${GREEN}📦 Building Release Artifacts...${NC}"
cd ../demo
trunk build --release
cd ../deploy

# 2. Get Infrastructure Outputs (if applied)
if [ -d ".terraform" ]; then
    echo -e "${GREEN}ℹ️  Reading Terraform outputs...${NC}"
    BUCKET_NAME=$(terraform output -raw s3_bucket_name 2>/dev/null || echo "")
    DIST_ID=$(terraform output -raw cloudfront_distribution_id 2>/dev/null || echo "")
    
    if [ -z "$BUCKET_NAME" ]; then
        echo "⚠️  Terraform outputs not found. Have you run 'terraform apply'?"
        echo "   Skipping automatic sync."
    else
        # 3. Sync to S3
        echo -e "${GREEN}☁️  Syncing to S3 Bucket: $BUCKET_NAME${NC}"
        # We build in ../demo, so artifacts are in ../demo/dist
        aws s3 sync ../demo/dist s3://$BUCKET_NAME --delete

        # 4. Invalidate (Optional but recommended)
        if [ ! -z "$DIST_ID" ]; then
            echo -e "${GREEN}🔄 Invalidating CloudFront Cache...${NC}"
            aws cloudfront create-invalidation --distribution-id "$DIST_ID" --paths "/*"
        fi
        
        echo -e "${GREEN}✅ Deployment Complete!${NC}"
        URL=$(terraform output -raw cloudfront_url)
        echo -e "🌍 Live at: https://$URL"
    fi
else
    echo "⚠️  Terraform not initialized. Run 'terraform init' && 'terraform apply' first."
fi
