import React, { useState, useEffect } from 'react';
import { BrowserRouter as Router, Routes, Route, Link, useNavigate, Navigate } from 'react-router-dom';
import request from './utils/request';
import './App.css';

const NewsHeader = ({ title, children }) => (
  <div className="news-header">
    <div className="news-brand">
      <span className="brand-icon">👺</span> 
      <div className="brand-text">
        <h1>文文。新聞</h1>
        <small>幻想乡最速放送</small>
      </div>
    </div>
    <div className="news-controls">
      {children}
    </div>
  </div>
);

function RequireAuth({ children }) {
  const token = localStorage.getItem('token');
  
  if (!token) {
    return <Navigate to="/login" replace />;
  }

  return children;
}

function Register() {
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const navigate = useNavigate();

  const handleRegister = async (e) => {
    e.preventDefault();
    try {
      const res = await request.post('/api/register', { username, password });
      if (res.status === 'registered') {
        alert(`注册成功!`);
        localStorage.setItem('token', res.token);
        navigate('/comments');
      }
    } catch (err) {
      console.error(err);
    }
  };

  return (
    <div className="paper-container center-layout">
      <div className="news-card">
        <div className="card-header">
          <h2>新读者注册</h2>
          <p>加入天狗新闻网，探寻真相！</p>
        </div>
        <form onSubmit={handleRegister}>
          <div className="form-group">
            <label>用户名</label>
            <input value={username} onChange={e => setUsername(e.target.value)} required />
          </div>
          <div className="form-group">
            <label>密码</label>
            <input type="password" value={password} onChange={e => setPassword(e.target.value)} required />
          </div>
          <button type="submit" className="btn-primary">注册账号</button>
        </form>
        <div className="card-footer">
          <Link to="/login" className="link-text"> 已有账户?点击登录</Link>
        </div>
      </div>
    </div>
  );
}

function Login() {
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const navigate = useNavigate();

  const handleLogin = async (e) => {
    e.preventDefault();
    try {
      const res = await request.post('/api/login', { username, password });
      if (res.status === 'success') {
        localStorage.setItem('token', res.token);
        navigate('/comments');
      }
    } catch (err) {
      console.error(err);
    }
  };

  return (
    <div className="paper-container center-layout">
      <div className="news-card">
        <div className="card-header">
          <h2>读者登录</h2>
          <p>文文。新闻</p>
        </div>
        <form onSubmit={handleLogin}>
          <div className="form-group">
            <label>用户名</label>
            <input value={username} onChange={e => setUsername(e.target.value)} required />
          </div>
          <div className="form-group">
            <label>密码</label>
            <input type="password" value={password} onChange={e => setPassword(e.target.value)} required />
          </div>
          <button type="submit" className="btn-primary">登录</button>
        </form>
        <div className="card-footer">
          <Link to="/register" className="link-text"> 还没有账号? 去注册</Link>
        </div>
      </div>
    </div>
  );
}

function Comments() {
  const [comments, setComments] = useState([]);
  const [newContent, setNewContent] = useState('');
  const navigate = useNavigate();

  const fetchComments = async () => {
    try {
      const res = await request.get('/api/comment');
      if (res.error) { 
         localStorage.removeItem('token');
         navigate('/login');
         return;
      }
      setComments(res); 
    } catch (err) {
      console.error("Failed to load comments");
    }
  };

  useEffect(() => {
    fetchComments();
  }, []);

  const handleSubmit = async (e) => {
    e.preventDefault();
    try {
      await request.post('/api/comment', { content: newContent });
      setNewContent('');
      fetchComments();
    } catch (err) {
      console.error(err);
    }
  };

  const logout = () => {
    localStorage.removeItem('token');
    navigate('/login');
  };

  return (
    <div className="app-wrapper">
      <NewsHeader>
        <button onClick={logout} className="btn-logout">登出</button>
      </NewsHeader>
      
      <div className="paper-container main-content">
        <div className="column-left">
          <div className="section-title">
            <h3>爆料角</h3>
            <span className="line"></span>
          </div>
          
          <div className="comment-list">
            {comments.length === 0 ? <p className="empty-state">暂无爆料，今天真是和平的一天啊...</p> : comments.map((c, idx) => (
              <div key={idx} className="comment-item">
                <div className="comment-meta">
                  <span className="reporter-name">记者: {c.username}</span>
                  <span className="tag">SCOOP!</span>
                </div>
                <div className="comment-body">
                  {c.content}
                </div>
              </div>
            ))}
          </div>
        </div>

        <div className="column-right">
          <div className="publish-box">
            <h3>撰写爆料</h3>
            <textarea 
              value={newContent} 
              onChange={e => setNewContent(e.target.value)} 
              placeholder="又发现了什么大新闻？快写下来！"
              rows="5"
            />
            <button onClick={handleSubmit} className="btn-submit">发布</button>
          </div>
          
          <div className="ad-box">
            <h4>广告位招租</h4>
            <p>河童重工最新科技！</p>
            <p>八云紫的隙间快递！</p>
          </div>
        </div>
      </div>
    </div>
  );
}

function App() {
  return (
    <Router>
      <Routes>
        <Route path="/" element={<Navigate to="/login" />} />
        <Route path="/login" element={<Login />} />
        <Route path="/register" element={<Register />} />
        <Route 
          path="/comments" 
          element={
            <RequireAuth>
              <Comments />
            </RequireAuth>
          } 
        />
      </Routes>
    </Router>
  );
}

export default App;