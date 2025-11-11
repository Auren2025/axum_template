use axum::{
    Router,       // 导入路由
    routing::get, // 导入 get 路由
};
use tokio::net::TcpListener; // 导入 TCP 监听器

// 1. 定义一个处理函数 (Handler)
//    它是一个异步函数，返回一个静态字符串
async fn root_handler() -> &'static str {
    "Hello, Rust! Hello, Axum!"
}

// 2. 定义主函数，使用 #[tokio::main] 宏
#[tokio::main]
async fn main() {
    // 3. 创建路由 (Router)
    //    将根路径 ("/") 绑定到我们的处理函数
    let app = Router::new().route("/", get(root_handler));

    // 4. 定义服务器监听的地址
    let addr = "127.0.0.1:3000";
    println!("🚀 Server listening on http://{addr}");

    // 5. 绑定地址并创建 TCP 监听器
    let listener = TcpListener::bind(addr).await.unwrap();

    // 6. 运行服务器
    axum::serve(listener, app).await.unwrap();
}
