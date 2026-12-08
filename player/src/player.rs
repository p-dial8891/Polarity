
use clap::Parser;
use futures::{future, prelude::*};
use tarpc::{
    context,
    server::{self, Channel, incoming::Incoming},
    tokio_serde::formats::Json,
};

use service::{Player, init_tracing};
use std::io::Error;
use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    time::Duration,
};

use tokio::fs;
use tokio::fs::{File, write};
use tokio::io::AsyncWriteExt;
use tokio::io::AsyncReadExt;
use tokio::runtime::Runtime;
use tokio::time::sleep; 

use std::error::Error as OtherError;
use std::io::BufReader;
use std::pin::Pin;
use std::path::Path;
use tls_rustls_0_23 as rustls;

use std::sync::{Arc, Mutex, LazyLock};
use reqwest::Client;
use reqwest::Url;
use rustls::{ClientConfig, RootCertStore};
use rustls_pki_types::CertificateDer;
use webpki_roots::TLS_SERVER_ROOTS;
use tokio::task::spawn_blocking;

use reqwest::blocking::{Client as SyncClient, Response as SyncResponse};
use std::io::Result as SyncResult;
use std::io::{Read as SyncRead, Write as SyncWrite};
use std::io::{Seek as SyncSeek, SeekFrom as SyncSeekFrom};
use std::io::ErrorKind::NotSeekable as SyncNotSeekable;
use std::fs::File as SyncFile;
// use std::vec::Vec;

use rodio::{Decoder, OutputStream, source::Source, Sink};

use bytes::Bytes;
 
mod options;
mod audio;

// This is the type that implements the generated World trait. It is the business logic
// and is used to start the server.
#[derive(Clone)]
struct PlayerServer {
    addr : SocketAddr,
	stream : Arc<Mutex<OutputStream>>,
	sink : Arc<Mutex<Sink>>
}

pub struct StreamingAdapter {
    response : SyncResponse,
    file : Option<SyncFile>
}

impl StreamingAdapter {
    fn from(r : SyncResponse) -> Self {
        StreamingAdapter {
            response : r,
            file : None
        }
    }
    fn from_stream(r : SyncResponse, path : &str) -> Self {
        StreamingAdapter {
            response : r,
            file : Some(SyncFile::create(path).unwrap())
        }
    }
}

impl SyncRead for StreamingAdapter {    
    fn read(&mut self, buf: &mut [u8]) -> SyncResult<usize> {
        let ret = self.response.read(buf);
        match self.file {
            Some(ref mut f) => {
                f.write_all(&buf[..*(ret.as_ref().unwrap())]);
            },
            None => {}
        }
        ret
    }
}

impl SyncSeek for StreamingAdapter {
    // Required method
    fn seek(&mut self, pos: SyncSeekFrom) -> SyncResult<u64> {
        Err(SyncNotSeekable.into())
    }
}

pub fn getResponse(path: String) -> SyncResponse {

    let mut cert_file2 = SyncFile::open("4267304690.der")
        .expect("Failed to open cert 2 file");
    let mut data_buf2 = Vec::new();
    let cert_byte_count2 = cert_file2
        .read_to_end(&mut data_buf2)
        .expect("Failed to read cert 2 file");
    println!("Certificate 2 bytes read: {}", cert_byte_count2);

    // Read certificate 3
    let mut cert_file3 = SyncFile::open("4256644734.der")
        .expect("Failed to open cert 3 file");
    let mut data_buf3 = Vec::new();
    let cert_byte_count3 = cert_file3
        .read_to_end(&mut data_buf3)
        .expect("Failed to read cert 3 file");
    println!("Certificate 3 bytes read: {}", cert_byte_count3);

    // Build reqwest client
    let client = SyncClient::builder()
		.use_rustls_tls()
        .add_root_certificate(reqwest::tls::Certificate::from_der(&data_buf2).unwrap())
        .add_root_certificate(reqwest::tls::Certificate::from_der(&data_buf3).unwrap())
        .build()
        .expect("Failed to build reqwest client");

    // Target URL
	let mut base_url = options::getHost();
	base_url.extend(["/api/audio/", path.as_str()]);
	println!("Url : {}", &base_url);
    let url = Url::parse(
        &base_url
    )
    .expect("Invalid URL");

    // Send request with Bearer token
    let mut response = client
        .get(url)
        .bearer_auth(options::getToken())
        .send()
        .expect("HTTP request failed");

    response
}

// async fn getBody(path: String) -> Bytes {
//     //env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

//     // Read certificate 2
//     let mut cert_file2 = tokio::fs::File::open("4267304690.der")
//         .await
//         .expect("Failed to open cert 2 file");
//     let mut data_buf2 = Vec::new();
//     let cert_byte_count2 = cert_file2
//         .read_to_end(&mut data_buf2)
//         .await
//         .expect("Failed to read cert 2 file");
//     println!("Certificate 2 bytes read: {}", cert_byte_count2);

//     // Read certificate 3
//     let mut cert_file3 = tokio::fs::File::open("4256644734.der")
//         .await
//         .expect("Failed to open cert 3 file");
//     let mut data_buf3 = Vec::new();
//     let cert_byte_count3 = cert_file3
//         .read_to_end(&mut data_buf3)
//         .await
//         .expect("Failed to read cert 3 file");
//     println!("Certificate 3 bytes read: {}", cert_byte_count3);
	
//     // Build reqwest client
//     let client = Client::builder()
// 		.use_rustls_tls()
//         .add_root_certificate(reqwest::tls::Certificate::from_der(&data_buf2).unwrap())
//         .add_root_certificate(reqwest::tls::Certificate::from_der(&data_buf3).unwrap())
//         .build()
//         .expect("Failed to build reqwest client");

//     // Target URL
// 	let mut base_url = options::getHost();
// 	base_url.extend(["/api/audio/", path.as_str()]);
// 	println!("Url : {}", &base_url);
//     let url = Url::parse(
// //        "https://www.emstreamer.online/api/audio/AwsMusic/Music/Cannons/Desire - Single/01 Desire.m4a"
//         &base_url
//     )
//     .expect("Invalid URL");

//     // Send request with Bearer token
//     let mut response = client
//         .get(url)
//         .bearer_auth(options::getToken()) // your token variable here
//         .send()
//         .await
//         .expect("HTTP request failed");

//     // Read the body
//     println!("Status: {}", response.status());

//     // Read the body
//     let body = response.bytes().await.expect("Error downloading.");
//     println!("Downloaded: {}", body.len());
	
//     body
// }

impl Player for PlayerServer {
    async fn play(self, _: context::Context, path: String) -> Result<(),()> {
		println!("Path recvd: {}", path);
		// let root_path = Path::new("music");
		// let temp_path = root_path.join(&path);
		// let final_path = &temp_path;
		// println!("Final path: {}", final_path.display());
        // let mut temp_path = String::from("music/");
        // temp_path.extend([&path,""]);
		// println!("Temp path: {}", temp_path);
        tokio::task::spawn_blocking( move || {
		    // audio::play(temp_path.as_path().to_str().unwrap(), self.sink); 
		    audio::play(&path, self.sink); 
		} );
		Ok(())
    }
	
	async fn skip(self, _: context::Context) -> Result<(),()> {
		tokio::task::spawn( async move {
            let mut sink = self.sink.lock().unwrap();
		    sink.skip_one(); } );
		Ok(())
	}
    
    async fn pause(self, _: context::Context) -> Result<(),()> {
        tokio::task::spawn( async move {
            let mut sink = self.sink.lock().unwrap();
            if sink.is_paused() {
                sink.play();
            } else {
                sink.pause();
            }
        } );
        Ok(())
    }
}

async fn spawn(fut: impl Future<Output = ()> + Send + 'static) {
    tokio::spawn(fut);
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
//    let server_addr = (IpAddr::V4(Ipv4Addr::new(192, 168, 1, 100)), 50051);
    let mut player_address = options::getPlayerAddress();
    let server_addr = (player_address, 50051);
    let mut retry_count = 3;

    while retry_count > 0
    {

    match tarpc::serde_transport::tcp::listen(&server_addr, Json::default).await
    {

        Ok(mut listener) => {
           tracing::info!("Listening on port {}", listener.local_addr().port());
           println!("Listening on port {}", listener.local_addr().port());
           listener.config_mut().max_frame_length(usize::MAX);
           listener
               // Ignore accept errors.
               .filter_map(|r| future::ready(r.ok()))
               .map(server::BaseChannel::with_defaults)
               // Limit channels to 1 per IP.
               .max_channels_per_key(1, |t| t.transport().peer_addr().unwrap().ip())
               // serve is generated by the service attribute. It takes as input any type implementing
               // the generated World trait.
               .map(|channel| {
				   static stream_handle : LazyLock<Arc<Mutex<OutputStream>>>  = 
				        LazyLock::new(|| { Arc::new( Mutex::new( rodio::OutputStreamBuilder::open_default_stream()
					        .expect("open default audio stream") ) ) } );
	               static sink : LazyLock<Arc<Mutex<Sink>>> =  
				        LazyLock::new(|| { 
                            let mut stream_data = (*stream_handle).lock().unwrap();
                            Arc::new( Mutex::new(
                                rodio::Sink::connect_new(&stream_data.mixer())))
                        } );
                   let server = PlayerServer {
					   addr: channel.transport().peer_addr().unwrap().clone(),
					   stream : (*stream_handle).clone(),
					   sink : (*sink).clone()
				   };
                   channel.execute(server.serve()).for_each(spawn)
               })
               // Max 10 channels.
               .buffer_unordered(10)
               .for_each(|_| async {})
               .await;
                break;
         }

         Err(_) => { eprintln!("Retry counter = {}", retry_count);
                     retry_count -= 1;
                     sleep(Duration::from_secs(10)).await; }

    }

    }

    Ok(())
}
