# axum

Rust + Axum + PostgreSQL 的 RESTful API 练习项目。

## 功能

- 用户列表查询 `GET /list`
- 创建用户 `POST /users`
- 删除用户 `DELETE /users/:id`

## 技术栈

- **Axum** — Rust 异步 Web 框架
- **SQLx** — 异步 PostgreSQL 驱动
- **Tokio** — 异步运行时
- **Serde** — JSON 序列化/反序列化

## 快速开始

```bash
# 配置数据库连接
export DATABASE_URL=postgres://user:password@localhost/dbname

# 运行
cargo run
# 服务监听 0.0.0.0:3000
```

## API 示例

```bash
# 查询用户列表
curl http://localhost:3000/list

# 创建用户
curl -X POST http://localhost:3000/users \
  -H "Content-Type: application/json" \
  -d '{"name": "Alice"}'

# 删除用户
curl -X DELETE http://localhost:3000/users/1
```

## 环境要求

- Rust 1.70+
- PostgreSQL
