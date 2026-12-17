# tcp4 — Ping・Pong・Close

WebSocket の制御フレームを使って、相手が応答できることを確かめ、通信を終了する。

## Apple Container での実行

初回は `tcp4/` で `make up` を実行する。`tcp4-net`（`172.16.4.0/24`）に2台が起動する。Wireshark でキャプチャを開始し、表示フィルターを `tcp.port == 8080` にしてから、順に実行する。

```sh
make server   # 172.16.4.2:8080 で待ち受ける
make client   # 172.16.4.3 から接続する
make ping     # Ping を送り、Pong の本文を確認する
make send     # 同じ接続で Hello, TCP! を送る
make close    # Close を交換し、サーバー側から TCP 接続を閉じる
```

`make ping` と `make send` は接続中に繰り返せる。応答と受信内容は `container logs tcp4-client` と `container logs tcp4-server` で確認する。

Close 後もサーバーは次の接続を待つ。再接続は `make client` から始める。`make stop` は Rust プログラムを停止し、`make down` は2台とネットワークを削除する。

## Wireshark での見方

HTTP Upgrade を省略しているため、[実測キャプチャ](demo.pcapng) を開いたら、TCP パケットを右クリックして「Decode As…」で TCP ポート 8080 に WebSocket を指定する。

| パケット番号 | 観察すること |
| --- | --- |
| 4、6 | Ping と Pong の本文はどちらも `abc`。マスクキーの分だけ Ping が4バイト長い |
| 8 | Pong の後も同じ TCP 接続で Text を送れる |
| 10、12 | WebSocket の Close を交換する。両方向とも終了コードは 1000 |
| 13、15 | TCP の FIN がサーバー、クライアントの順で届く |

この実験ではクライアントが Ping と Close を開始する。本文は125バイトまでの単一フレームに限定し、Close は本文なし、または終了コード 1000 のみを扱う。

## 制御フレームの種類

受信側はヘッダーの opcode を見て処理を選ぶ。制御フレームはすべて FIN=1 で、本文は最大125バイト。クライアントから送るときだけ本文をマスクする。

| フレーム | opcode | 先頭の1バイト | 受信したときの処理 |
| --- | --- | --- | --- |
| Ping | `0x9` | `0x89` | 同じ本文を入れた Pong を返す |
| Pong | `0xA` | `0x8A` | 送った Ping と本文が一致するか確認する |
| Close | `0x8` | `0x88` | まだ Close を送っていなければ Close を返す |

## 動作確認

同じ TCP 接続で次の順にフレームを送る。表の本文はマスクを外した値を示す。

| 順番 | 方向 | フレーム | 本文 |
| --- | --- | --- | --- |
| 1 | クライアント → サーバー | Ping | `abc` |
| 2 | サーバー → クライアント | Pong | `abc` |
| 3 | クライアント → サーバー | Text | `Hello, TCP!` |
| 4 | クライアント → サーバー | Close | 正常終了を示す 1000（`03 e8`） |
| 5 | サーバー → クライアント | Close | 同じ終了コード 1000（`03 e8`） |

Pong を受け取った後も、サーバーに `Hello, TCP!` が表示されることを確認する。Close の送受信が済んだらサーバーから TCP 接続を閉じる。Wireshark では WebSocket の Close と TCP の FIN をそれぞれ追う。

制御フレームは [RFC 6455 §5.5](https://www.rfc-editor.org/rfc/rfc6455.html#section-5.5)、終了手順は [§7.1](https://www.rfc-editor.org/rfc/rfc6455.html#section-7.1) を参照。
