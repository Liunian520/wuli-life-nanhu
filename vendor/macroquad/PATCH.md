# Macroquad 0.4.16 · 字体图集换行修复

此目录是 Windows 和 Web 共用的 Cargo 补丁。根清单锁定版本，防止常规依赖更新绕过修复。请将整个目录和根清单、锁文件一起保留。

原始包为 [crates.io 上的 macroquad 0.4.16](https://crates.io/crates/macroquad/0.4.16)，对应上游提交 [5e9b5ca](https://github.com/not-fl3/macroquad/tree/5e9b5ca912ac65962c05c0da842a4a70eaae34b9)。压缩包 SHA-256 为 `1cbd54d99d4d3ac59deed7ee4927bbbf4eb33a55635530af3be9395a55746090`。

保留原包的 `src/`、README、[MIT](LICENSE-MIT) 和 [Apache-2.0](LICENSE-APACHE) 许可。内置字体 ProggyClean 的[许可](LICENSE-ProggyClean)来自 [Proggy Fonts](https://github.com/bluescan/proggyfonts/blob/master/LICENSE)。Cargo 清单沿用发布包的依赖与功能配置，省略示例、测试、示例资源配置及开发配置。

本地只改动 `src/text/atlas.rs` 中 `Atlas::cache_sprite` 的行宽判断。放置字形前必须把左侧间距计入宽度，在较宽整数类型中计算。以宽 512、间距 2、游标 502 为例，8 像素字形可放在本行，9 像素字形必须换行。旧条件会把后者放到右端 513，触发无谓的扩容与重排。

上游发布包含等效修复的版本后，可移除根清单的本地补丁与版本固定，单独更新 macroquad 锁项。核对边界条件，复测中文菜单、缩放恢复与 Windows 和 wasm32 的锁定构建，再移除此目录。
