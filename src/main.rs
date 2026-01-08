use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::{Request, Response, body::Incoming, service::service_fn};
use hyper_util::{
    client::legacy::{Client, connect::HttpConnector},
    rt::{TokioExecutor, TokioIo},
};
use std::{convert::Infallible, net::SocketAddr};
use tokio::net::TcpListener;

use hyper::server::conn::http1::Builder;

#[tokio::main]
async fn main() {
    let addr: SocketAddr = "127.0.0.1:7878".parse().unwrap();
    let listener = TcpListener::bind(addr).await.unwrap();

    println!("Rust proxy listening on http://{}", addr);

    type HttpClient = Client<HttpConnector, Full<Bytes>>;
    let client: HttpClient = Client::builder(TokioExecutor::new()).build_http();

    loop {
        let (stream, _) = listener.accept().await.unwrap();
        let io = TokioIo::new(stream);
        let client = client.clone();

        tokio::spawn(async move {
            let service = service_fn(move |req| proxy(req, client.clone()));
            if let Err(err) = Builder::new().serve_connection(io, service).await {
                eprintln!("Connection error: {:?}", err);
            }
        });
    }
}

async fn proxy(
    req: Request<Incoming>,
    client: Client<HttpConnector, Full<Bytes>>,
) -> Result<Response<Full<Bytes>>, Infallible> {
    let path = req
        .uri()
        .path_and_query()
        .map(|p| p.as_str())
        .unwrap_or("/");

    let uri = format!("http://127.0.0.1:8080{}", path).parse().unwrap();

    let (mut parts, body) = req.into_parts();

    parts.uri = uri;

    let body_bytes = body.collect().await.unwrap().to_bytes();

    let new_req = Request::from_parts(parts, Full::new(body_bytes));

    let res = client.request(new_req).await.unwrap();

    let (parts, body) = res.into_parts();
    let bytes = body.collect().await.unwrap().to_bytes();

    Ok(Response::from_parts(parts, Full::new(bytes)))
}
