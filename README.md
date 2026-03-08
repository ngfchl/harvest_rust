# Harvest-RS

PT站点管理工具，使用 Rust + Actix-web + SeaORM 重新实现。

## 功能特性

- **站点管理** - 管理多个 PT 站点的账号、cookie、passkey
- **自动签到** - 定时自动签到
- **数据抓取** - 抓取站点用户数据（上传量、下载量等）
- **刷流** - Free 刷流、RSS 刷流
- **辅种** - 辅种支持
- **种子搜索** - 跨站点搜索
- **WebSocket** - 实时通信
- **定时任务** - 异步任务处理

## 技术栈

- **Web框架**: Actix-web 4.x
- **ORM**: SeaORM 1.x
- **数据库**: PostgreSQL / SQLite
- **缓存**: Redis
- **任务调度**: tokio-cron-scheduler
- **异步运行时**: Tokio

## 快速开始

### 环境要求

- Rust 1.75+
- PostgreSQL 或 SQLite
- Redis

### 安装

```bash
# 克隆仓库
git clone https://github.com/ngfchl/harvest_rust.git
cd harvest_rust

# 复制配置文件
cp .env.example .env

# 编辑配置文件
vim .env

# 构建项目
cargo build --release

# 运行
cargo run --release
```

### Docker 部署

```bash
# 构建镜像
docker build -t harvest-rs .

# 运行容器
docker run -d \
  --name harvest \
  -p 8000:8000 \
  -v $(pwd)/data:/app/data \
  -e DATABASE_URL=sqlite:///app/data/data.db \
  -e REDIS_URL=redis://redis:6379/10 \
  harvest-rs
```

## API 文档

### 认证

- `POST /api/v1/auth/login` - 用户登录
- `POST /api/v1/auth/register` - 用户注册
- `POST /api/v1/auth/refresh` - 刷新令牌

### 站点管理

- `GET /api/v1/mysite` - 获取站点列表
- `POST /api/v1/mysite` - 创建站点
- `GET /api/v1/mysite/{id}` - 获取站点详情
- `PUT /api/v1/mysite/{id}` - 更新站点
- `DELETE /api/v1/mysite/{id}` - 删除站点
- `POST /api/v1/mysite/{id}/sign` - 签到
- `POST /api/v1/mysite/{id}/info` - 获取站点信息
- `POST /api/v1/mysite/search` - 搜索种子

### 下载器管理

- `GET /api/v1/option/downloader` - 获取下载器列表
- `POST /api/v1/option/downloader` - 创建下载器
- `PUT /api/v1/option/downloader/{id}` - 更新下载器
- `DELETE /api/v1/option/downloader/{id}` - 删除下载器

### 定时任务

- `GET /api/v1/option/task` - 获取任务列表
- `POST /api/v1/option/task` - 创建任务
- `DELETE /api/v1/option/task/{id}` - 删除任务

### WebSocket

- `GET /ws` - WebSocket 连接

## 项目结构

```
harvest-rs/
├── src/
│   ├── config/          # 配置模块
│   ├── db/              # 数据库模块
│   │   ├── entities/    # SeaORM 实体定义
│   │   └── migration.rs # 数据库迁移
│   ├── handlers/        # HTTP 处理器
│   │   ├── auth.rs      # 认证相关
│   │   ├── mysite.rs    # 站点管理
│   │   ├── option.rs    # 下载器/任务管理
│   │   ├── source.rs    # RSS/种子处理
│   │   ├── tmdb.rs      # TMDB API
│   │   └── ws.rs        # WebSocket
│   ├── middleware/      # 中间件
│   ├── models/          # 数据模型
│   ├── services/        # 业务逻辑
│   ├── tasks/           # 定时任务
│   ├── utils/           # 工具函数
│   └── main.rs          # 入口文件
├── Cargo.toml
├── .env.example
└── README.md
```

## License

MIT
