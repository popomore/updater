# updater

Rust 2024 CLI，统一查看项目依赖、开发环境和开发工具的可用更新。支持单项升级，默认预览；不负责发版。

```sh
updater upgrade pnpm semver          # 在项目内预览兼容更新
updater upgrade pnpm semver --apply  # 再次检查并执行
updater upgrade mise node            # 预览 mise upgrade --no-prune node
updater upgrade brew ripgrep         # 预览 brew upgrade --formula ripgrep
```

`upgrade` 每次重新查询，候选版本不是锁定版本。pnpm 使用 `outdated --compatible` 和 `update --ignore-scripts`，不主动跨越声明范围，依赖构建脚本不会执行。原生管理器可能同时修改关联依赖、锁文件或全局环境。仅在可信目录运行。执行后复查目标是否仍列为过期，不保证精确安装版本，不自动回滚。

```sh
cargo build --locked
./target/debug/updater managers
./target/debug/updater check
./target/debug/updater check brew
```

在可信项目目录内运行。默认调用 PATH 中可用的 `mise outdated --json`、`brew outdated --json=v2 --formula`，当前目录有 `pnpm-lock.yaml` 时还会调用 `pnpm outdated --format json`。指定管理器会跳过自动检测。检查可能联网，原生工具可能更新缓存或加载项目配置。任一检查失败或没有可用管理器时返回非零。

## 扩展

在 `src/managers.rs` 注册 Manager，提供检测、原生命令参数、JSON 解析器和测试。候选版本取自管理器报告，不保证符合统一策略（例如 pnpm latest 可能跨大版本）。

不重复配置 Source：包名和作用域到 registry 的映射归原生工具管理。只有当多个管理器需要自行查询同一服务时才提取共享客户端。单个目标按原生规则选源，不合并不同源的版本。
