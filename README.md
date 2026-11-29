# ShareCursor 简体中文版

本仓库是 [phun333/ShareCursor](https://github.com/phun333/ShareCursor) 的简体中文汉化版 只翻译界面文字 功能和原版一致

ShareCursor 是开源的低延迟软件 KVM  在局域网内让 macOS 和 Windows 共用一套键盘鼠标 并同步剪贴板和拖放文件 端到端加密 不经过云端

## 汉化范围

- 菜单栏和系统托盘菜单
- 设置和显示器排列窗口  自动加载系统中文字体 macOS 用冬青黑体或华文黑体 Windows 用微软雅黑
- 设置校验的错误提示
- Windows 安装程序

界面文字不使用中文标点 用空格分隔  命令行参数和日志保持英文

## 下载

到 [Releases](https://github.com/eddielee214/ShareCursor-zh/releases) 下载

- macOS  `ShareCursor-zh-<版本>-arm64.dmg` 仅支持 Apple 芯片
- Windows  `ShareCursor-zh-Setup-<版本>.exe` 64 位

安装包没有签名 第一次打开会有系统安全提示

- macOS 提示已损坏时 在终端运行 `xattr -cr /Applications/ShareCursor.app`  首次运行要在 系统设置 隐私与安全性 里给 辅助功能 和 输入监控 权限
- Windows SmartScreen 拦截时点 更多信息 再点 仍要运行

## 使用

两台电脑都打开 ShareCursor  点菜单里的 设置和显示器排列  两边填相同的配对码并保存  两台电脑都点 开始 连接成功后 把鼠标推到屏幕边缘就会切到另一台

## 许可证

与原项目相同 MIT 或 Apache-2.0  见 LICENSE-MIT 和 LICENSE-APACHE
