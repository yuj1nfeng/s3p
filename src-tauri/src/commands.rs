use crate::s3_client::S3Manager;
use crate::types::*;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

// 全局 S3 管理器
lazy_static::lazy_static! {
    static ref S3_MANAGER: Arc<RwLock<S3Manager>> = Arc::new(RwLock::new(S3Manager::new()));
    static ref CONNECTIONS: Arc<RwLock<Vec<S3Connection>>> = Arc::new(RwLock::new(Vec::new()));
}

/// 添加 S3 连接
#[tauri::command]
pub async fn add_connection(
    name: String,
    endpoint: String,
    region: String,
    access_key: String,
    secret_key: String,
    use_ssl: bool,
    force_path_style: bool,
    provider: String,
) -> Result<OperationResult<String>, String> {
    let conn = S3Connection {
        id: Uuid::new_v4().to_string(),
        name,
        endpoint,
        region,
        access_key,
        secret_key,
        use_ssl,
        force_path_style,
        provider,
    };

    let manager = S3_MANAGER.read().await;
    match manager.add_connection(&conn).await {
        Ok(_) => {
            drop(manager);
            let mut connections = CONNECTIONS.write().await;
            connections.push(conn.clone());
            Ok(OperationResult::ok(conn.id))
        }
        Err(e) => Ok(OperationResult::err(e.to_string())),
    }
}

/// 移除连接
#[tauri::command]
pub async fn remove_connection(id: String) -> Result<OperationResult<()>, String> {
    let manager = S3_MANAGER.read().await;
    manager.remove_connection(&id).await;
    drop(manager);

    let mut connections = CONNECTIONS.write().await;
    connections.retain(|c| c.id != id);

    Ok(OperationResult::ok(()))
}

/// 列出所有连接
#[tauri::command]
pub async fn list_connections() -> Result<Vec<S3Connection>, String> {
    let connections = CONNECTIONS.read().await;
    Ok(connections.clone())
}

/// 测试连接
#[tauri::command]
pub async fn test_connection(
    endpoint: String,
    region: String,
    access_key: String,
    secret_key: String,
    use_ssl: bool,
    force_path_style: bool,
) -> Result<OperationResult<()>, String> {
    let conn = S3Connection {
        id: "test".to_string(),
        name: "test".to_string(),
        endpoint,
        region,
        access_key,
        secret_key,
        use_ssl,
        force_path_style,
        provider: "s3".to_string(),
    };

    let manager = S3Manager::new();
    match manager.create_client(&conn).await {
        Ok(_) => Ok(OperationResult::ok(())),
        Err(e) => Ok(OperationResult::err(e.to_string())),
    }
}

/// 更新连接
#[tauri::command]
pub async fn update_connection(conn: S3Connection) -> Result<OperationResult<()>, String> {
    // 先移除旧的
    let manager = S3_MANAGER.read().await;
    manager.remove_connection(&conn.id).await;
    drop(manager);

    // 添加新的
    let manager = S3_MANAGER.read().await;
    match manager.add_connection(&conn).await {
        Ok(_) => {
            drop(manager);
            let mut connections = CONNECTIONS.write().await;
            if let Some(pos) = connections.iter().position(|c| c.id == conn.id) {
                connections[pos] = conn;
            }
            Ok(OperationResult::ok(()))
        }
        Err(e) => Ok(OperationResult::err(e.to_string())),
    }
}

/// 列出存储桶
#[tauri::command]
pub async fn list_buckets(conn_id: String) -> Result<OperationResult<Vec<S3Bucket>>, String> {
    let manager = S3_MANAGER.read().await;
    match manager.list_buckets(&conn_id).await {
        Ok(buckets) => Ok(OperationResult::ok(buckets)),
        Err(e) => Ok(OperationResult::err(e.to_string())),
    }
}

/// 列出对象
#[tauri::command]
pub async fn list_objects(
    conn_id: String,
    bucket: String,
    prefix: String,
) -> Result<OperationResult<Vec<S3Object>>, String> {
    let manager = S3_MANAGER.read().await;
    match manager.list_objects(&conn_id, &bucket, &prefix).await {
        Ok(objects) => Ok(OperationResult::ok(objects)),
        Err(e) => Ok(OperationResult::err(e.to_string())),
    }
}

/// 上传文件
#[tauri::command]
pub async fn upload_file(
    conn_id: String,
    bucket: String,
    key: String,
    file_path: String,
) -> Result<OperationResult<()>, String> {
    let manager = S3_MANAGER.read().await;
    match manager.upload_file(&conn_id, &bucket, &key, &file_path).await {
        Ok(_) => Ok(OperationResult::ok(())),
        Err(e) => Ok(OperationResult::err(e.to_string())),
    }
}

/// 下载文件
#[tauri::command]
pub async fn download_file(
    conn_id: String,
    bucket: String,
    key: String,
    file_path: String,
) -> Result<OperationResult<()>, String> {
    let manager = S3_MANAGER.read().await;
    match manager.download_file(&conn_id, &bucket, &key, &file_path).await {
        Ok(_) => Ok(OperationResult::ok(())),
        Err(e) => Ok(OperationResult::err(e.to_string())),
    }
}

/// 删除对象
#[tauri::command]
pub async fn delete_object(
    conn_id: String,
    bucket: String,
    key: String,
) -> Result<OperationResult<()>, String> {
    let manager = S3_MANAGER.read().await;
    match manager.delete_object(&conn_id, &bucket, &key).await {
        Ok(_) => Ok(OperationResult::ok(())),
        Err(e) => Ok(OperationResult::err(e.to_string())),
    }
}

/// 创建存储桶
#[tauri::command]
pub async fn create_bucket(
    conn_id: String,
    bucket: String,
    region: String,
) -> Result<OperationResult<()>, String> {
    let manager = S3_MANAGER.read().await;
    match manager.create_bucket(&conn_id, &bucket, &region).await {
        Ok(_) => Ok(OperationResult::ok(())),
        Err(e) => Ok(OperationResult::err(e.to_string())),
    }
}

/// 删除存储桶
#[tauri::command]
pub async fn delete_bucket(
    conn_id: String,
    bucket: String,
) -> Result<OperationResult<()>, String> {
    let manager = S3_MANAGER.read().await;
    match manager.delete_bucket(&conn_id, &bucket).await {
        Ok(_) => Ok(OperationResult::ok(())),
        Err(e) => Ok(OperationResult::err(e.to_string())),
    }
}

/// 获取文件 URL
#[tauri::command]
pub async fn get_file_url(
    conn_id: String,
    bucket: String,
    key: String,
    expires_in: u64,
) -> Result<OperationResult<String>, String> {
    let manager = S3_MANAGER.read().await;
    match manager.get_presigned_url(&conn_id, &bucket, &key, expires_in).await {
        Ok(url) => Ok(OperationResult::ok(url)),
        Err(e) => Ok(OperationResult::err(e.to_string())),
    }
}

/// 传输文件 (S3 <-> S3 或 Local <-> S3)
#[tauri::command]
pub async fn transfer_file(
    from_conn_id: Option<String>,
    from_bucket: Option<String>,
    from_key: String,
    to_conn_id: Option<String>,
    to_bucket: Option<String>,
    to_key: String,
) -> Result<OperationResult<()>, String> {
    // 简化实现：先下载到临时文件，再上传
    use std::env::temp_dir;
    
    let temp_path = temp_dir().join(format!("s3p_{}", Uuid::new_v4()));
    let temp_path_str = temp_path.to_string_lossy().to_string();

    // 从源下载
    if let Some(conn_id) = from_conn_id {
        if let Some(bucket) = from_bucket {
            let manager = S3_MANAGER.read().await;
            match manager.download_file(&conn_id, &bucket, &from_key, &temp_path_str).await {
                Ok(_) => {},
                Err(e) => return Ok(OperationResult::err(format!("下载失败：{}", e))),
            }
        }
    }

    // 上传到目标
    if let Some(conn_id) = to_conn_id {
        if let Some(bucket) = to_bucket {
            let manager = S3_MANAGER.read().await;
            match manager.upload_file(&conn_id, &bucket, &to_key, &temp_path_str).await {
                Ok(_) => {
                    let _ = std::fs::remove_file(&temp_path);
                    return Ok(OperationResult::ok(()));
                }
                Err(e) => return Ok(OperationResult::err(format!("上传失败：{}", e))),
            }
        }
    }

    Ok(OperationResult::ok(()))
}

/// 同步文件
#[tauri::command]
pub async fn sync_files(
    _from_conn_id: Option<String>,
    _from_bucket: Option<String>,
    _from_prefix: String,
    _to_conn_id: Option<String>,
    _to_bucket: Option<String>,
    _to_prefix: String,
) -> Result<OperationResult<()>, String> {
    // TODO: 实现同步逻辑
    Ok(OperationResult::ok(()))
}

/// 在系统文件管理器中打开
#[tauri::command]
pub async fn open_in_finder(path: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

/// 获取系统信息
#[tauri::command]
pub async fn get_system_info() -> SystemInfo {
    SystemInfo {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        version: std::env::consts::FAMILY.to_string(),
    }
}
