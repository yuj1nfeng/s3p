# S3P - S3 客户端

一个美观、跨平台的 S3 客户端，支持所有 S3 兼容服务。

![S3P Banner](https://img.shields.io/badge/S3P-Client-blue)
![License](https://img.shields.io/badge/license-MIT-green)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)

## ✨ 特性

- 🌐 **全平台支持** - Windows, macOS, Linux
- ☁️ **S3 兼容** - AWS S3, MinIO, Cloudflare R2, 阿里云 OSS, 腾讯云 COS 等
- 🔐 **多连接管理** - 同时管理多个 S3 服务器
- 📁 **文件浏览** - 直观的文件列表和目录导航
- ⬆️⬇️ **上传下载** - 快速文件传输
- 🔄 **S3 到 S3 传输** - 直接在服务器间传输文件
- 🎨 **精美 UI** - 原生 macOS Finder 和 Windows 资源管理器风格

## 📦 安装

### 从 Release 下载

访问 [Releases](https://github.com/yourusername/s3p/releases) 下载预编译版本：

- **Windows**: `S3P_x64_setup.exe` (NSIS 安装程序)
- **macOS**: `S3P.dmg` (支持 Intel 和 Apple Silicon)
- **Linux**: `S3P.AppImage` 或 `.deb` 包

### 自行编译

#### 系统要求

**Windows:**
- Windows 10/11
- Visual Studio 2019+ with C++ tools
- WebView2 (Windows 11 自带)

**macOS:**
- macOS 10.15+
- Xcode Command Line Tools
- `xcode-select --install`

**Linux (Ubuntu/Debian):**
```bash
sudo apt update
sudo apt install -y \
  libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  libgtk-3-dev \
  libjavascriptcoregtk-4.1-dev \
  libsoup-3.0-dev \
  pkg-config
```

#### 编译步骤

1. **安装 Rust**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

2. **安装 Tauri CLI**
```bash
cargo install tauri-cli
```

3. **安装 Node.js** (v18+)
```bash
# 从 https://nodejs.org 下载或使用 nvm
```

4. **克隆项目**
```bash
git clone https://github.com/yourusername/s3p.git
cd s3p
```

5. **安装依赖**
```bash
npm install
```

6. **开发模式**
```bash
npm run tauri dev
```

7. **构建发布版**
```bash
# Windows
npm run tauri build -- --target x86_64-pc-windows-msvc

# macOS (Intel)
npm run tauri build -- --target x86_64-apple-darwin

# macOS (Apple Silicon)
npm run tauri build -- --target aarch64-apple-darwin

# Universal macOS (同时支持 Intel 和 M1/M2)
lipo -create -output src-tauri/target/release/S3P \
  src-tauri/target/x86_64-apple-darwin/release/S3P \
  src-tauri/target/aarch64-apple-darwin/release/S3P
```

构建产物在 `src-tauri/target/release/bundle/` 目录。

## 📖 使用指南

### 添加 S3 连接

1. 点击侧边栏 ➕ 按钮
2. 填写连接信息：
   - **连接名称**: 自定义名称
   - **服务提供商**: AWS S3 / MinIO / Cloudflare R2 / 其他
   - **端点**: 如 `s3.amazonaws.com` 或 `s3.us-east-1.amazonaws.com`
   - **区域**: 如 `us-east-1`
   - **Access Key**: 你的访问密钥
   - **Secret Key**: 你的秘密密钥
   - **SSL**: 勾选使用 HTTPS
   - **路径样式**: MinIO 等需要勾选
3. 点击"测试连接"验证
4. 点击"保存"

### 文件操作

- **浏览**: 点击存储桶查看文件，点击文件夹进入
- **上传**: 点击"上传"按钮选择本地文件
- **下载**: 点击文件行的 ⬇️ 按钮
- **删除**: 点击文件行的 🗑️ 按钮
- **S3 到 S3**: 拖拽文件到另一个连接的面板

### 双面板模式 (开发中)

按 `F3` 或点击菜单打开双面板，可以从一个 S3 服务器直接拖拽文件到另一个。

## 🛠️ 技术栈

- **前端**: React 18 + Vite
- **后端**: Rust + Tauri 2
- **S3 SDK**: aws-sdk-rust
- **样式**: 原生 macOS/Windows 设计语言

## 📝 配置文件

连接信息保存在：
- **Windows**: `%APPDATA%\com.s3p.client\connections.json`
- **macOS**: `~/Library/Application Support/com.s3p.client/connections.json`
- **Linux**: `~/.config/com.s3p.client/connections.json`

## 🔒 安全

- 所有密钥本地加密存储
- 支持 SSL/TLS 加密传输
- 不收集任何用户数据

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！

## 📄 许可证

MIT License

## 📧 联系

Email: 296519653@qq.com

---

Built with ❤️ using Tauri
