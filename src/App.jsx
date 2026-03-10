import { useState, useEffect } from 'react'
import Sidebar from './components/Sidebar'
import ConnectionManager from './components/ConnectionManager'
import FileBrowser from './components/FileBrowser'
import './App.css'

function App() {
  const [connections, setConnections] = useState([])
  const [selectedConnection, setSelectedConnection] = useState(null)
  const [showConnectionManager, setShowConnectionManager] = useState(false)
  const [currentBucket, setCurrentBucket] = useState(null)
  const [currentPath, setCurrentPath] = useState('')

  // 加载连接列表
  useEffect(() => {
    loadConnections()
  }, [])

  async function loadConnections() {
    try {
      const { invoke } = window.__TAURI__.core
      const list = await invoke('list_connections')
      setConnections(list)
      if (list.length > 0 && !selectedConnection) {
        setSelectedConnection(list[0])
      }
    } catch (error) {
      console.error('加载连接失败:', error)
    }
  }

  function handleSelectConnection(conn) {
    setSelectedConnection(conn)
    setCurrentBucket(null)
    setCurrentPath('')
  }

  function handleAddConnection() {
    setShowConnectionManager(true)
  }

  function handleConnectionSaved() {
    setShowConnectionManager(false)
    loadConnections()
  }

  return (
    <div className="app">
      <Sidebar
        connections={connections}
        selectedConnection={selectedConnection}
        onSelectConnection={handleSelectConnection}
        onAddConnection={handleAddConnection}
      />
      
      <main className="main-content">
        {selectedConnection ? (
          <FileBrowser
            connection={selectedConnection}
            currentBucket={currentBucket}
            currentPath={currentPath}
            onBucketChange={setCurrentBucket}
            onPathChange={setCurrentPath}
          />
        ) : (
          <div className="welcome">
            <h1>👋 欢迎使用 S3P</h1>
            <p>请选择或添加一个 S3 连接开始使用</p>
            <button className="btn btn-primary" onClick={handleAddConnection}>
              ➕ 添加连接
            </button>
          </div>
        )}
      </main>

      {showConnectionManager && (
        <ConnectionManager
          onSave={handleConnectionSaved}
          onClose={() => setShowConnectionManager(false)}
        />
      )}
    </div>
  )
}

export default App
