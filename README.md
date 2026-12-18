# Learn WebSocket

websocketの勉強用

普通のtcp通信からどういうステップでwebsocketが生まれるのか的な

## 概要

- tcp1: 基本的なTCP通信の確認
- tcp2: FIN命令を送らずに接続を維持
- tcp3: WebSocketフレームを送る
- tcp3-2: websocketのマスキングを触る
- tcp4: closeフレームやping/pongフレームの確認
- tcp5: http upgradeによるWebSocket接続の確認
