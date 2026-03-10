# S3P 编译说明

## 编译步骤

### 1. 确保所有依赖已安装

```bash
# Rust
source $HOME/.cargo/env

# 验证
rustc --version
cargo --version
```

### 2. 安装前端依赖

```bash
cd /home/yujf/.copaw/workspace/S3P
npm install
```

### 3. 构建前端

```bash
npm run build
```

### 4. 编译 Tauri

```bash
source $HOME/.cargo/env
npm run tauri build
```

### 5. 编译产物位置

```
src-tauri/target/release/bundle/
├── appimage/      # Linux AppImage
├── deb/           # Debian/Ubuntu 包
└── rpm/           # RedHat/Fedora 包
```

## 跨平台编译

### Windows
需要在 Windows 上使用 Visual Studio 2019+ 编译

### macOS
```bash
# Intel
cargo tauri build --target x86_64-apple-darwin

# Apple Silicon
cargo tauri build --target aarch64-apple-darwin

# Universal (合并两个架构)
lipo -create \
  src-tauri/target/x86_64-apple-darwin/release/S3P \
  src-tauri/target/aarch64-apple-darwin/release/S3P \
  -output src-tauri/target/release/universal/S3P
```

## 当前状态

✅ 前端已构建
⚠️ Rust 代码需要修复 AWS SDK API 兼容性问题

## 替代方案

由于 AWS SDK Rust 版本更新频繁，建议使用以下替代方案：

1. 使用 `aws-sdk-s3` 的最新稳定版本
2. 或使用 `s3` crate (更轻量)
3. 或直接使用 HTTP REST API

## 联系

Email: 296519653@qq.com
