---
description: Analyzes the current project for credential files, secret variables, user-dependent settings, old libraries, and other obvious things that will need to be addressed before a commit to a public repository.
---

# Security & Pre-Commit Audit

This workflow scans the codebase for security risks, hardcoded secrets, and user-specific paths to prevent accidental leakage in public repositories.

## 1. Scan for Credential Files
Search for common files that often contain secrets and should likely be gitignored.

```bash
# Search for .env, private keys, and credential files, ignoring target and node_modules
find . -type f \( -name ".env*" -o -name "*.pem" -o -name "*.key" -o -name "id_rsa" -o -name "*.json" \) -not -path "*/target/*" -not -path "*/node_modules/*" -not -path "*/.git/*"
```

## 2. Scan for Hardcoded Secrets
Grep for common variable names indicating secrets.
*Note: This might produce false positives (e.g., `APP_SECRET` usage in code logic).*

```bash
# Search for keywords like KEY, SECRET, PASSWORD, TOKEN
grep -rE "API_KEY|SECRET|PASSWORD|TOKEN|AWS_access|ghp_" . --exclude-dir={target,node_modules,.git}
```

## 3. Scan for User-Specific Paths
Check for absolute paths that might break on other machines (e.g., `/Users/nick`).

```bash
# Search for the current user's home directory path usage
grep -r "/Users/$USER" . --exclude-dir={target,node_modules,.git}
```

## 4. Audit Dependencies
Check for known vulnerabilities in dependencies.

### Rust
```bash
# If cargo-audit is installed
if command -v cargo-audit &> /dev/null; then
    cargo audit
else
    echo "cargo-audit not installed. Run 'cargo install cargo-audit' to use this step."
fi
```

### Node/JS
```bash
# If package.json exists
if [ -f "package.json" ]; then
    npm audit
fi
```

## 5. Check Gitignore
Ensure that `.env` and `target` directories are properly ignored.

```bash
cat .gitignore
```

## 6. Loose Ends Check
Find incomplete work or temporary hacks before committing.

```bash
grep -rE "TODO|FIXME|HACK|XXX" . --exclude-dir={target,node_modules,.git}
```
