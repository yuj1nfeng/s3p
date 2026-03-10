import { useState } from 'react'
import './ConnectionManager.css'

export default function ConnectionManager({ onSave, onClose }) {
  const [formData, setFormData] = useState({
    name: '',
    endpoint: '',
    region: 'us-east-1',
    access_key: '',
    secret_key: '',
    use_ssl: true,
    force_path_style: false,
    provider: 's3'
  })
  const [testing, setTesting] = useState(false)
  const [testResult, setTestResult] = useState(null)

  function handleChange(e) {
    const { name, value, type, checked } = e.target
    setFormData(prev => ({
      ...prev,
      [name]: type === 'checkbox' ? checked : value
    }))
  }

  async function handleTest() {
    setTesting(true)
    setTestResult(null)
    try {
      const { invoke } = window.__TAURI__.core
      const result = await invoke('test_connection', {
        endpoint: formData.endpoint,
        region: formData.region,
        accessKey: formData.access_key,
        secretKey: formData.secret_key,
        useSsl: formData.use_ssl,
        forcePathStyle: formData.force_path_style
      })
      setTestResult(result)
    } catch (error) {
      setTestResult({ success: false, error: error.message })
    } finally {
      setTesting(false)
    }
  }

  async function handleSave() {
    try {
      const { invoke } = window.__TAURI__.core
      await invoke('add_connection', {
        name: formData.name,
        endpoint: formData.endpoint,
        region: formData.region,
        accessKey: formData.access_key,
        secretKey: formData.secret_key,
        useSsl: formData.use_ssl,
        forcePathStyle: formData.force_path_style,
        provider: formData.provider
      })
      onSave()
    } catch (error) {
      alert('保存失败：' + error.message)
    }
  }

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal" onClick={e => e.stopPropagation()}>
        <div className="modal-header">
          <h2>添加 S3 连接</h2>
          <button className="modal-close" onClick={onClose}>✕</button>
        </div>

        <div className="modal-body">
          <div className="form-group">
            <label>连接名称</label>
            <input
              type="text"
              name="name"
              value={formData.name}
              onChange={handleChange}
              placeholder="例如：我的 AWS 存储"
            />
          </div>

          <div className="form-group">
            <label>服务提供商</label>
            <select name="provider" value={formData.provider} onChange={handleChange}>
              <option value="s3">Amazon S3</option>
              <option value="minio">MinIO</option>
              <option value="r2">Cloudflare R2</option>
              <option value="oss">阿里云 OSS</option>
              <option value="cos">腾讯云 COS</option>
              <option value="other">其他 S3 兼容</option>
            </select>
          </div>

          <div className="form-group">
            <label>端点</label>
            <input
              type="text"
              name="endpoint"
              value={formData.endpoint}
              onChange={handleChange}
              placeholder="例如：s3.amazonaws.com 或 s3.us-east-1.amazonaws.com"
            />
          </div>

          <div className="form-group">
            <label>区域</label>
            <input
              type="text"
              name="region"
              value={formData.region}
              onChange={handleChange}
              placeholder="例如：us-east-1"
            />
          </div>

          <div className="form-row">
            <div className="form-group">
              <label>Access Key</label>
              <input
                type="text"
                name="access_key"
                value={formData.access_key}
                onChange={handleChange}
                placeholder="AKIAIOSFODNN7EXAMPLE"
              />
            </div>

            <div className="form-group">
              <label>Secret Key</label>
              <input
                type="password"
                name="secret_key"
                value={formData.secret_key}
                onChange={handleChange}
                placeholder="wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY"
              />
            </div>
          </div>

          <div className="form-group checkbox-group">
            <label className="checkbox-label">
              <input
                type="checkbox"
                name="use_ssl"
                checked={formData.use_ssl}
                onChange={handleChange}
              />
              使用 SSL (HTTPS)
            </label>
          </div>

          <div className="form-group checkbox-group">
            <label className="checkbox-label">
              <input
                type="checkbox"
                name="force_path_style"
                checked={formData.force_path_style}
                onChange={handleChange}
              />
              强制路径样式 (用于 MinIO 等)
            </label>
          </div>

          {testResult && (
            <div className={`test-result ${testResult.success ? 'success' : 'error'}`}>
              {testResult.success ? '✅ 连接成功' : `❌ 连接失败：${testResult.error}`}
            </div>
          )}
        </div>

        <div className="modal-footer">
          <button 
            className="btn btn-outline" 
            onClick={handleTest}
            disabled={testing}
          >
            {testing ? '测试中...' : '测试连接'}
          </button>
          <div className="modal-actions">
            <button className="btn btn-outline" onClick={onClose}>
              取消
            </button>
            <button className="btn btn-primary" onClick={handleSave}>
              保存
            </button>
          </div>
        </div>
      </div>
    </div>
  )
}
