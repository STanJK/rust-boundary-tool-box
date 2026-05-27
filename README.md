# Boundary 社区服工具箱

这是 Boundary 社区服工具箱的原生 Rust + Slint 版本。项目把安装、卸载、启动、诊断、更新、社区服列表、GitHub 代理和 VNT 联机功能收敛到一个 Windows 桌面程序里。

## 近期更新

- 开放 VNT 联机页面，移除暂未开放遮罩，可直接配置并启动联机平台。
- 联机页新增 P2P 直连 / 中转连接选项，支持按网络环境切换连接方式。
- 优化联机页布局和节点列表显示，提升运行状态、服务器和联机节点信息的可读性。
- 下载代理选择增加自动选择入口，并按测速延迟优先排列可用节点。

## 快速入口

- 架构说明：[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- 代码地图：[docs/CODE_MAP.md](docs/CODE_MAP.md)
- 代码规范：[docs/STYLE.md](docs/STYLE.md)
- 本地开发：[docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)
- 发布流程：[docs/RELEASE.md](docs/RELEASE.md)
- 常见问题排查：[docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md)

## 技术栈

- UI：Slint 1.16
- 主逻辑：Rust 2024
- 网络：blocking `reqwest`，后台线程执行
- 压缩包：`zip`
- 运行时诊断：`sysinfo`、`netstat2`
- Windows 集成：`windows`、`winreg`
- VNT 联机：本地 vendored `vendor/vnt`

## 常用命令

```powershell
cargo fmt --check
$env:BOUNDARY_PAYLOAD_ROOT='D:\GitHub\PVE一键启动包\边境'; cargo test --all-targets
$env:BOUNDARY_PAYLOAD_ROOT='D:\GitHub\PVE一键启动包\边境'; cargo clippy --all-targets -- -D warnings
$env:BOUNDARY_PAYLOAD_ROOT='D:\GitHub\PVE一键启动包\边境'; cargo build --release
```

`BOUNDARY_PAYLOAD_ROOT` 指向本地私有载荷目录。公开源码构建允许缺少该目录，但生成的 exe 会带空 payload，不能作为正式安装包发布。

## 重要约束

- 不要在 Slint 回调里做耗时文件、网络或进程操作；放到后台线程，通过 `AppMessage` 回到 UI。
- 不要把在线下载的 ProjectRebound、BoundaryMetaServer、Node.js 目录放进内嵌 payload。
- Release 资产保持 `boundary_toolbox.exe` 名称，自动更新逻辑优先识别这个文件。
- 不要上传 PowerShell 脚本或本地临时构建文件。
