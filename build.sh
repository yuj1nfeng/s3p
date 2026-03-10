#!/bin/bash

# S3P 编译脚本
# 用于在 Windows 和 macOS 上编译 S3P 客户端

set -e

echo "🚀 S3P 编译脚本"
echo "================"

# 检查环境
check_env() {
  echo ""
  echo "📋 检查环境..."
  
  if ! command -v rustc &> /dev/null; then
    echo "❌ Rust 未安装"
    echo "请运行：curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
  fi
  
  if ! command -v cargo &> /dev/null; then
    echo "❌ Cargo 未安装"
    exit 1
  fi
  
  if ! command -v node &> /dev/null; then
    echo "❌ Node.js 未安装"
    echo "请从 https://nodejs.org 下载安装"
    exit 1
  fi
  
  if ! command -v npm &> /dev/null; then
    echo "❌ npm 未安装"
    exit 1
  fi
  
  echo "✅ Rust: $(rustc --version)"
  echo "✅ Node.js: $(node --version)"
  echo "✅ npm: $(npm --version)"
}

# 安装依赖
install_deps() {
  echo ""
  echo "📦 安装依赖..."
  npm install
}

# 构建前端
build_frontend() {
  echo ""
  echo "🎨 构建前端..."
  npm run build
}

# 编译 Tauri
build_tauri() {
  echo ""
  echo "🔨 编译 Tauri..."
  
  if [[ "$OSTYPE" == "darwin"* ]]; then
    echo "🍎 macOS  detected"
    echo "正在编译 macOS 版本..."
    
    # 编译 Universal Binary (Intel + Apple Silicon)
    echo "编译 x86_64 架构..."
    cargo tauri build --target x86_64-apple-darwin
    
    echo "编译 aarch64 架构..."
    cargo tauri build --target aarch64-apple-darwin
    
    # 合并为 Universal Binary
    echo "创建 Universal Binary..."
    mkdir -p src-tauri/target/release/universal
    lipo -create \
      src-tauri/target/x86_64-apple-darwin/release/S3P \
      src-tauri/target/aarch64-apple-darwin/release/S3P \
      -output src-tauri/target/release/universal/S3P
    
    echo "✅ macOS 编译完成"
    echo "输出目录：src-tauri/target/release/bundle/"
    
  elif [[ "$OSTYPE" == "msys" || "$OSTYPE" == "win32" ]]; then
    echo "🪟 Windows detected"
    echo "正在编译 Windows 版本..."
    
    cargo tauri build --target x86_64-pc-windows-msvc
    
    echo "✅ Windows 编译完成"
    echo "输出目录：src-tauri/target/release/bundle/"
    
  elif [[ "$OSTYPE" == "linux-gnu" ]]; then
    echo "🐧 Linux detected"
    echo "正在编译 Linux 版本..."
    
    cargo tauri build
    
    echo "✅ Linux 编译完成"
    echo "输出目录：src-tauri/target/release/bundle/"
  fi
}

# 打包
package() {
  echo ""
  echo "📦 打包..."
  
  BUILD_DIR="src-tauri/target/release/bundle"
  
  if [[ -d "$BUILD_DIR" ]]; then
    echo "构建产物:"
    ls -lh "$BUILD_DIR"
  fi
}

# 主流程
main() {
  check_env
  install_deps
  build_frontend
  build_tauri
  package
  
  echo ""
  echo "✅ 编译完成!"
  echo ""
  echo "📦 构建产物位置:"
  echo "   Windows: src-tauri/target/release/bundle/msi/"
  echo "   macOS:   src-tauri/target/release/bundle/dmg/"
  echo "   Linux:   src-tauri/target/release/bundle/appimage/"
}

main "$@"
