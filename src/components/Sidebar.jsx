import './Sidebar.css'

export default function Sidebar({ 
  connections, 
  selectedConnection, 
  onSelectConnection,
  onAddConnection 
}) {
  return (
    <aside className="sidebar">
      <div className="sidebar-header">
        <h1 className="logo">☁️ S3P</h1>
        <button className="btn btn-small btn-outline" onClick={onAddConnection}>
          ➕
        </button>
      </div>

      <div className="sidebar-section">
        <h3 className="section-title">连接</h3>
        <div className="connection-list">
          {connections.map(conn => (
            <div
              key={conn.id}
              className={`connection-item ${selectedConnection?.id === conn.id ? 'active' : ''}`}
              onClick={() => onSelectConnection(conn)}
            >
              <div className="connection-icon">
                {conn.provider === 'aws' ? '🟠' : 
                 conn.provider === 'minio' ? '🔵' :
                 conn.provider === 'r2' ? '🟡' : '☁️'}
              </div>
              <div className="connection-info">
                <div className="connection-name">{conn.name}</div>
                <div className="connection-endpoint">{conn.endpoint}</div>
              </div>
            </div>
          ))}
        </div>
      </div>

      <div className="sidebar-footer">
        <div className="sidebar-info">
          <span>S3P v0.1.0</span>
        </div>
      </div>
    </aside>
  )
}
