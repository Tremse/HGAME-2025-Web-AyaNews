# bot/bot.py
import requests
import time
import random
import sys
import os

# 目标地址：在 docker-compose 网络中，主服务通常叫 web 或 frontend
# 我们这里假设主服务名叫 'web'，端口 80
TARGET_URL = os.environ.get("TARGET_URL", "http://localhost:80")

# 模拟的新闻标题库
NEWS_TITLES = [
    "【独家】博丽灵梦再次因没钱而喝西北风",
    "【速报】红魔馆上空出现不明飞行物",
    "【震惊】雾之湖的冰精竟然是个天才？",
    "【深度】守矢神社的信仰收集计划大揭秘",
    "【八卦】爱丽丝的人偶似乎又增加了",
    "【社会】隙间妖怪偷吃贡品被抓现行",
    "【生活】永远亭推出新款提神药剂",
    "【突发】冥界幽灵因樱花盛开导致交通拥堵"
]

def log(msg):
    print(f"[Aya-Bot] {msg}", flush=True)

def wait_for_service():
    """等待主服务启动"""
    while True:
        try:
            requests.get(f"{TARGET_URL}/", timeout=2)
            log("目标服务已上线，准备开始工作...")
            return
        except:
            log("等待目标服务启动中...")
            time.sleep(3)

def register_and_login():
    """注册并获取 Token"""
    username = "Aya"
    password = "camera_is_my_life"
    
    # 1. 尝试注册
    try:
        requests.post(f"{TARGET_URL}/api/register", json={
            "username": username, "password": password
        })
    except:
        pass

    try:
        res = requests.post(f"{TARGET_URL}/api/login", json={
            "username": username, "password": password
        })
        if res.status_code == 200:
            token = res.json().get("token")
            log(f"登录成功！Token: {token[:10]}...")
            return token
    except Exception as e:
        log(f"登录失败: {e}")
    
    return None

def run_loop(token):
    headers = {
        "Authorization": token,
        "User-Agent": "Bunbunmaru-Official-Recorder/1.0",
        "Accept": "application/json",
        "flag": os.environ.get("FLAG")
    }

    while True:
        try:
            action = random.choice(["POST"]) 

            if action == "GET":
                requests.get(f"{TARGET_URL}/api/comment", headers=headers, timeout=5)
            else:
                title = random.choice(NEWS_TITLES)
                content = f"文文新闻独家报道：{title} (取材时间: {time.strftime('%H:%M:%S')})"
                requests.post(f"{TARGET_URL}/api/comment", headers=headers, json={"content": content}, timeout=5)
                log(f"发布了一条大新闻: {title}")

            time.sleep(random.uniform(5, 20))

        except Exception as e:
            pass

if __name__ == "__main__":
    wait_for_service()
    token = register_and_login()
    if token:
        run_loop(token)
    else:
        log("无法获取 Token，Bot 退出")