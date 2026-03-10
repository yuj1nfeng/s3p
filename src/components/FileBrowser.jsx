import { useState, useEffect } from 'react'
import './FileBrowser.css'

export default function FileBrowser({
  connection,
  currentBucket,
  currentPath,
  onBucketChange,
  onPathChange
}) {
  const [buckets, setBuckets] = useState([])
  const [objects, setObjects] = useState([])
  const [loading, setLoading] = useState(false)
  const [selectedBucket, setSelectedBucket] = useState(currentBucket || '')
  const [path, setPath] = useState(currentPath || '')
  const [bucketLoading, setBucketLoading] = useState(false)

  useEffect(() => {
    if (connection) {
      loadBuckets()
    }
  }, [connection])

  useEffect(() => {
    if (selectedBucket) {
      loadObjects()
    }
  }, [selectedBucket, path])

  async function loadBuckets() {
    setBucketLoading(true)
    try {
      const { invoke } = window.__TAURI__.core
      const result = await invoke('list_buckets', { connId: connection.id })
      console.log('存储桶列表结果:', result)
      if (result && result.success && result.data) {
        setBuckets(result.data)
        // 如果有存储桶，选择第一个
        if (result.data.length > 0 && !currentBucket) {
          const firstBucket = result.data[0].name
          setSelectedBucket(firstBucket)
          onBucketChange(firstBucket)
        }
      } else if (result && result.error) {
        console.error('获取存储桶失败:', result.error)
      }
    } catch (error) {
      console.error('加载存储桶失败:', error)
    } finally {
      setBucketLoading(false)
    }
  }

  async function loadObjects() {
    setLoading(true)
    try {
      const { invoke } = window.__TAURI__.core
      const result = await invoke('list_objects', {
        connId: connection.id,
        bucket: selectedBucket,
        prefix: path
      })
      console.log('对象列表结果:', result)
      if (result && result.success && result.data) {
        setObjects(result.data)
      } else if (result && result.error) {
        console.error('获取对象失败:', result.error)
      }
    } catch (error) {
      console.error('加载对象失败:', error)
    } finally {
      setLoading(false)
    }
  }

  function handleBucketChange(e) {
    const bucket = e.target.value
    setSelectedBucket(bucket)
    setPath('')
    onBucketChange(bucket)
  }

  function handleNavigate(folder) {
    setPath(folder)
    onPathChange(folder)
  }

  function handleBack() {
    const parts = path.split('/').filter(Boolean)
    parts.pop()
    const newPath = parts.join('/') + (parts.length ? '/' : '')
    setPath(newPath)
    onPathChange(newPath)
  }

  async function handleUpload() {
    // TODO: 实现上传
    alert('上传功能开发中')
  }

  async function handleDownload(obj) {
    try {
      const { invoke } = window.__TAURI__.core
      const result = await invoke('download_file', {
        connId: connection.id,
        bucket: selectedBucket,
        key: obj.key,
        filePath: `/tmp/${obj.key.split('/').pop()}`
      })
      if (result.success) {
        alert('下载成功')
      } else {
        alert('下载失败：' + result.error)
      }
    } catch (error) {
      alert('下载失败：' + error.message)
    }
  }

  async function handleDelete(obj) {
    if (!confirm(`确定要删除 ${obj.key} 吗？`)) return
    
    try {
      const { invoke } = window.__TAURI__.core
      const result = await invoke('delete_object', {
        connId: connection.id,
        bucket: selectedBucket,
        key: obj.key
      })
      if (result.success) {
        loadObjects()
      } else {
        alert('删除失败：' + result.error)
      }
    } catch (error) {
      alert('删除失败：' + error.message)
    }
  }

  function formatSize(size) {
    if (size === 0) return ''
    const units = ['B', 'KB', 'MB', 'GB', 'TB']
    const i = Math.floor(Math.log(size) / Math.log(1024))
    return (size / Math.pow(1024, i)).toFixed(1) + ' ' + units[i]
  }

  function formatDate(dateStr) {
    if (!dateStr) return ''
    return new Date(dateStr).toLocaleString('zh-CN')
  }

  return (
    <div className="file-browser">
      <div className="browser-toolbar">
        <select value={selectedBucket} onChange={handleBucketChange}>
          <option value="">选择存储桶</option>
          {buckets.map(bucket => (
            <option key={bucket.name} value={bucket.name}>
              🪣 {bucket.name}
            </option>
          ))}
        </select>

        <div className="path-bar">
          {path && (
            <button className="btn-back" onClick={handleBack}>←</button>
          )}
          <span className="path-text">{path || '/'}</span>
        </div>

        <button className="btn btn-primary btn-small" onClick={handleUpload}>
          ⬆️ 上传
        </button>
      </div>

      <div className="file-list">
        {loading ? (
          <div className="loading">加载中...</div>
        ) : objects.length === 0 ? (
          <div className="empty">此目录为空</div>
        ) : (
          <table>
            <thead>
              <tr>
                <th className="col-name">名称</th>
                <th className="col-size">大小</th>
                <th className="col-date">修改时间</th>
                <th className="col-actions">操作</th>
              </tr>
            </thead>
            <tbody>
              {objects.map(obj => (
                <tr key={obj.key}>
                  <td className="col-name">
                    <div className="file-icon">
                      {obj.is_dir ? '📁' : '📄'}
                    </div>
                    <span 
                      className="file-name"
                      onClick={() => obj.is_dir && handleNavigate(obj.key)}
                    >
                      {obj.key.split('/').filter(Boolean).pop() || obj.key}
                    </span>
                  </td>
                  <td className="col-size">{formatSize(obj.size)}</td>
                  <td className="col-date">{formatDate(obj.last_modified)}</td>
                  <td className="col-actions">
                    {!obj.is_dir && (
                      <>
                        <button 
                          className="btn-icon"
                          onClick={() => handleDownload(obj)}
                          title="下载"
                        >
                          ⬇️
                        </button>
                        <button 
                          className="btn-icon"
                          onClick={() => handleDelete(obj)}
                          title="删除"
                        >
                          🗑️
                        </button>
                      </>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  )
}
