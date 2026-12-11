# serverstatus-stat

基于现有 **ServerStatus-Rust** 扩展的轻量级历史统计服务与 SAO 暗黑荧光绿风格前端（含 Natural Earth 高精度可交互 3D 点阵地球、点阵集群状态矩阵、三网延迟/丢包分桶条与 `uPlot` 历史波动曲线）。

## 架构职责

- **实时展示（1s）**：前端直接按 `liveIntervalMs`（默认 `1000ms`）拉取 `serverstatus-rust` 原版的 `/json/stats.json`，与原版更新速度完全一致，不经过统计服务中转。
- **历史统计（`backend/`）**：Rust 服务低频定时拉取 `/json/stats.json`（默认每 `15s`）写入 SQLite (WAL) 并每 5 分钟降采样聚合，对外提供：
  - `GET /api/buckets`：各节点最近 24 个时间桶的三网延迟与丢包摘要
  - `GET /api/nodes/:name/history?range=1h|6h|24h|7d|30d`：单节点 CPU/内存/网络/三网延迟历史波动曲线
  - `GET /api/health`：健康检查

## 项目结构

- `backend/`：Rust (`axum` + `tokio` + `rusqlite` bundled SQLite + `rustls`) 历史采集与查询服务，含纯后端 `backend/Dockerfile`
- `frontend/`：Vue 3 + Nuxt 3 (SSG) + Tailwind CSS v4 + uPlot + 自定义 Canvas 3D 点阵地球
- `deploy/nginx.conf.example`：统一反向代理配置模板（推荐部署方式）
- `Dockerfile` & `docker-compose.yml`：单容器一体化镜像（后端 + 静态前端打包在一起）

## 节点经纬度与站点配置

编辑 `frontend/public/site-config.json`（构建静态文件后也可直接修改，无需重新编译）：

- `upstreamStatsUrl`：实时 `stats.json` 地址（统一反代部署填 `"/json/stats.json"`，独立调试可填 `"https://status.example.com/json/stats.json"`）
- `apiBase`：统计后端地址（统一反代或单容器部署留空 `""`，跨域分离部署填 `"https://stat-api.example.com"`）
- `matrixText`：右上角集群状态空闲态点阵字（最多 4 位字母/数字，如 `"STAT"`）
- `nodes.<name>`：按 `stats.json` 中的节点 `name` 手动配置 `city`、`lat`、`lng`、`group`（以及可选的 `cpuCores`、`trafficLimitGb`、`expireAt`）

## 部署方式

### 方式一：统一反向代理部署（推荐）
1. 构建静态前端：`cd frontend && pnpm install && pnpm generate`，将 `frontend/.output/public/` 拷贝至 `/var/www/serverstatus-stat`，并将 `site-config.json` 中 `upstreamStatsUrl` 改为 `"/json/stats.json"`、`apiBase` 留空 `""`。
2. 使用 `backend/Dockerfile` 启动纯统计后端容器（挂载 `/data` 持久化 SQLite，将 `STAT_UPSTREAM_URL` 指向原 `serverstatus-rust` 的 `/json/stats.json`）。
3. 参考 `deploy/nginx.conf.example` 配置统一代理：`/` 托管静态页、`/json/stats.json` 反代到 `serverstatus-rust`、`/api/` 反代到 `serverstatus-stat`。

### 方式二：单 Docker 一体化部署
```bash
docker compose up -d --build
```
访问 `http://<server>:8080` 即可。
