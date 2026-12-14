# Switchboard

一个极简的桌面服务面板：**看状态、开、关**。常驻系统托盘，单个 JSON 文件，无数据库。

技术栈：**Tauri v2 (Rust) + React/TypeScript + Tailwind CSS**。

![platform](https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-blue)
![stack](https://img.shields.io/badge/stack-Tauri%202%20%2B%20Rust-orange)

## 设计理念

**不按应用分类，按“判断依据”分类；一个状态 = 一张小卡片。**

- 每张卡片有自己的判断依据（进程名 / 端口 / 进程+端口 / 命令 / 网址 / 代理连通 / 容器 / PID 文件 / Tailscale 状态）和自己的开启/结束按钮
- 同一程序的多个状态建多张卡片，填写相同的 `statusGroup` 后会收进一张程序卡片里嵌套显示，例如 veee 的「运行」和「连接」

界面保持最简：小卡片上只有**图标、名称、运行/停止二元状态、开启/结束按钮**。点卡片编辑，ESC 或点蒙层关闭弹窗。

## 功能

- 后台轮询进程、端口、命令、HTTP、代理、Docker、Tailscale 状态
- 系统托盘实时显示状态，可直接开启/结束
- 同一程序的多个状态可归入「状态组」，在总览页收进一张程序卡片里嵌套展示
- 中英双语，默认跟随系统；默认亮色主题，可切暗色
- 图标从 lucide-react 图标库里挑，不用手打 emoji
- 绿色便携：可执行文件旁放 `data/` 目录即把配置带在身边
- AI 友好：JSON Schema + 中英配置说明 + 一键复制提示词 + JSON 编辑/导入/导出

## 开发

前置：Node.js 18+、pnpm、Rust stable、[Tauri v2 系统依赖](https://v2.tauri.app/start/prerequisites/)。

```bash
pnpm install
pnpm tauri dev       # 开发
pnpm tauri build     # 生产构建
```

## 配置

完整说明：[`docs/CONFIG.zh-CN.md`](docs/CONFIG.zh-CN.md) / [`docs/CONFIG.en.md`](docs/CONFIG.en.md) / [`docs/config.schema.json`](docs/config.schema.json)。

默认带四个示例服务（veee、Node.js、Tailscale、Docker）。旧版本配置文件会在启动时自动迁移到新模型。

- 普通模式：系统配置目录（设置里可查看）
- 便携模式：可执行文件旁创建 `data/` 目录

## 目录

```
src/                    React 界面
  App.tsx               总览页
  components/          小卡片、编辑器、设置、通用弹窗、图标选择器
  icons.ts              lucide 图标注册表
  i18n.ts               中英文字典 + AI 提示词
src-tauri/src/
  config.rs             简化的数据模型、默认值、旧配置迁移
  system.rs             各类状态判断、启停命令
  tray.rs               托盘菜单
  commands.rs           Tauri IPC
docs/                   配置 Schema 与中英说明
```

## 注意

- 命令在 Unix 上通过 `sh -c`、Windows 上通过 `cmd /C` 执行。
- 配置中的命令会以当前用户权限执行，请只写信任的命令。
- 关闭窗口默认只是隐藏到托盘；点击托盘图标或托盘菜单「打开面板」可重新打开，选择「退出 Switchboard」才会结束程序。

## License

MIT
