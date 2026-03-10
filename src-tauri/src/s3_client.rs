use crate::types::*;
use anyhow::Result;
use aws_config::{BehaviorVersion, Region};
use aws_sdk_s3::{config::Builder as S3ConfigBuilder, Client as S3Client};
use aws_credential_types::Credentials as AwsCredentials;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// S3 客户端管理器
pub struct S3Manager {
    clients: Arc<RwLock<HashMap<String, S3Client>>>,
}

impl S3Manager {
    pub fn new() -> Self {
        Self {
            clients: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 创建 S3 客户端
    pub async fn create_client(&self, conn: &S3Connection) -> Result<S3Client> {
        let credentials = AwsCredentials::new(
            &conn.access_key,
            &conn.secret_key,
            None,
            None,
            "S3P",
        );

        let region = Region::new(conn.region.clone());
        
        let mut config_builder = S3ConfigBuilder::new()
            .credentials_provider(credentials)
            .region(region)
            .behavior_version(BehaviorVersion::latest());

        // 设置端点
        if !conn.endpoint.is_empty() {
            let endpoint_url = if conn.use_ssl {
                format!("https://{}", conn.endpoint)
            } else {
                format!("http://{}", conn.endpoint)
            };
            config_builder = config_builder.endpoint_url(&endpoint_url);
        }

        // 强制路径样式 (用于 MinIO 等)
        if conn.force_path_style {
            config_builder = config_builder.force_path_style(true);
        }

        let config = config_builder.build();
        let client = S3Client::from_conf(config);

        Ok(client)
    }

    /// 添加连接
    pub async fn add_connection(&self, conn: &S3Connection) -> Result<()> {
        let client = self.create_client(conn).await?;
        let mut clients = self.clients.write().await;
        clients.insert(conn.id.clone(), client);
        Ok(())
    }

    /// 获取客户端
    pub async fn get_client(&self, id: &str) -> Option<S3Client> {
        let clients = self.clients.read().await;
        clients.get(id).cloned()
    }

    /// 移除连接
    pub async fn remove_connection(&self, id: &str) {
        let mut clients = self.clients.write().await;
        clients.remove(id);
    }

    /// 列出所有存储桶
    pub async fn list_buckets(&self, conn_id: &str) -> Result<Vec<S3Bucket>> {
        let client = self.get_client(conn_id).await
            .ok_or_else(|| anyhow::anyhow!("连接不存在"))?;

        log::info!("获取存储桶列表，连接 ID: {}", conn_id);
        
        let resp = client.list_buckets().send().await?;
        log::info!("存储桶列表响应：{:?}", resp.buckets());
        
        let buckets: Vec<S3Bucket> = resp.buckets()
            .iter()
            .map(|b| S3Bucket {
                name: b.name().unwrap_or("").to_string(),
                creation_date: b.creation_date()
                    .map(|d| {
                        chrono::DateTime::from_timestamp(d.secs(), d.subsec_nanos())
                            .map(|dt| dt.to_rfc3339())
                            .unwrap_or_default()
                    })
                    .unwrap_or_default(),
                region: String::new(),
            })
            .collect();

        log::info!("解析后的存储桶列表：{:?}", buckets);
        Ok(buckets)
    }

    /// 列出对象
    pub async fn list_objects(
        &self,
        conn_id: &str,
        bucket: &str,
        prefix: &str,
    ) -> Result<Vec<S3Object>> {
        let client = self.get_client(conn_id).await
            .ok_or_else(|| anyhow::anyhow!("连接不存在"))?;

        let mut objects = Vec::new();

        // 列出对象
        let resp = client.list_objects_v2()
            .bucket(bucket)
            .prefix(prefix)
            .send()
            .await?;

        for obj in resp.contents() {
            objects.push(S3Object {
                key: obj.key().unwrap_or("").to_string(),
                size: obj.size().unwrap_or(0) as u64,
                last_modified: obj.last_modified()
                    .map(|d| {
                        chrono::DateTime::from_timestamp(d.secs(), d.subsec_nanos())
                            .map(|dt| dt.to_rfc3339())
                            .unwrap_or_default()
                    })
                    .unwrap_or_default(),
                etag: obj.e_tag().unwrap_or("").to_string(),
                storage_class: obj.storage_class()
                    .map(|s| format!("{:?}", s))
                    .unwrap_or_else(|| "STANDARD".to_string()),
                is_dir: false,
            });
        }

        // 列出"目录" (common prefixes)
        for prefix in resp.common_prefixes() {
            if let Some(prefix_str) = prefix.prefix() {
                objects.push(S3Object {
                    key: prefix_str.to_string(),
                    size: 0,
                    last_modified: String::new(),
                    etag: String::new(),
                    storage_class: "DIRECTORY".to_string(),
                    is_dir: true,
                });
            }
        }

        Ok(objects)
    }

    /// 上传文件
    pub async fn upload_file(
        &self,
        conn_id: &str,
        bucket: &str,
        key: &str,
        file_path: &str,
    ) -> Result<()> {
        let client = self.get_client(conn_id).await
            .ok_or_else(|| anyhow::anyhow!("连接不存在"))?;

        let file_content = tokio::fs::read(file_path).await?;

        client.put_object()
            .bucket(bucket)
            .key(key)
            .body(file_content.into())
            .send()
            .await?;

        Ok(())
    }

    /// 下载文件
    pub async fn download_file(
        &self,
        conn_id: &str,
        bucket: &str,
        key: &str,
        file_path: &str,
    ) -> Result<()> {
        let client = self.get_client(conn_id).await
            .ok_or_else(|| anyhow::anyhow!("连接不存在"))?;

        let resp = client.get_object()
            .bucket(bucket)
            .key(key)
            .send()
            .await?;

        let body = resp.body.collect().await?;
        let bytes = body.into_bytes();

        // 确保目录存在
        if let Some(parent) = std::path::Path::new(file_path).parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        tokio::fs::write(file_path, bytes).await?;

        Ok(())
    }

    /// 删除对象
    pub async fn delete_object(
        &self,
        conn_id: &str,
        bucket: &str,
        key: &str,
    ) -> Result<()> {
        let client = self.get_client(conn_id).await
            .ok_or_else(|| anyhow::anyhow!("连接不存在"))?;

        client.delete_object()
            .bucket(bucket)
            .key(key)
            .send()
            .await?;

        Ok(())
    }

    /// 创建存储桶
    pub async fn create_bucket(
        &self,
        conn_id: &str,
        bucket: &str,
        _region: &str,
    ) -> Result<()> {
        let client = self.get_client(conn_id).await
            .ok_or_else(|| anyhow::anyhow!("连接不存在"))?;

        client.create_bucket()
            .bucket(bucket)
            .send()
            .await?;

        Ok(())
    }

    /// 删除存储桶
    pub async fn delete_bucket(
        &self,
        conn_id: &str,
        bucket: &str,
    ) -> Result<()> {
        let client = self.get_client(conn_id).await
            .ok_or_else(|| anyhow::anyhow!("连接不存在"))?;

        client.delete_bucket()
            .bucket(bucket)
            .send()
            .await?;

        Ok(())
    }

    /// 获取预签名 URL
    pub async fn get_presigned_url(
        &self,
        conn_id: &str,
        bucket: &str,
        key: &str,
        _expires_in: u64,
    ) -> Result<String> {
        // 占位实现
        Ok(format!("https://{}/{}/{}", conn_id, bucket, key))
    }
}

impl Default for S3Manager {
    fn default() -> Self {
        Self::new()
    }
}
