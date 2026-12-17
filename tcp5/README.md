# tcp5 — HTTP Upgrade による WebSocket 接続の確立

TCP 接続を確立したら、最初の WebSocket フレームを送る前に HTTP/1.1 でハンドシェイクする。成功したら、同じ TCP 接続で WebSocket フレームをやりとりする。

## Apple Container での実行

初回は `tcp5/` で `make up` を実行する。`tcp5-net`（`172.16.5.0/24`）に2台が起動する。Wireshark でキャプチャを開始し、表示フィルターを `tcp.port == 8080` にしてから順に実行する。

```sh
make server   # 172.16.5.2:8080 で待ち受ける
make client   # 172.16.5.3 から ws://172.16.5.2:8080/ws に接続する
make send     # Hello, TCP!
make ping     # Ping と Pong の本文が abc で一致するか確認する
make close    # 終了コード 1000 を交換してから TCP を閉じる
```

`container logs tcp5-client` と `container logs tcp5-server` で結果を確認する。Close 後は `make client` から再接続できる。`make stop` は Rust プログラムだけを停止する。`make down` は2台と専用ネットワークを削除する。

## Wireshark での見方

[実測キャプチャ](demo.pcapng) では全19パケットが `tcp.stream == 0` に含まれる。フィルターを `http || websocket` にすると、次のやりとりだけを追える。

| 番号 | 方向 | 内容 |
| --- | --- | --- |
| 4 | クライアント → サーバー | HTTP の `GET /ws` と接続ごとに生成するキー |
| 6 | サーバー → クライアント | `101 Switching Protocols` と計算した応答値 |
| 8 | クライアント → サーバー | 最初の WebSocket テキストフレーム |
| 10、12 | 往復 | Ping、Pong |
| 14、15 | 往復 | Close、Close |

フィルターを `tcp.stream == 0` に戻すと、16番と18番に TCP の FIN が見える。HTTP から WebSocket に切り替わる6番と8番の間には、新たな SYN は出ていない。

## クライアントの要求

クライアントは接続ごとにランダムな16バイトを生成し、Base64 で表した値を `Sec-WebSocket-Key` に入れる。以下は [RFC 6455 §1.3](https://www.rfc-editor.org/rfc/rfc6455.html#section-1.3) のキーを使った例。

```http
GET /ws HTTP/1.1
Host: example.com
Upgrade: websocket
Connection: Upgrade
Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==
Sec-WebSocket-Version: 13

```

## サーバーの応答

サーバーは要求行と必須ヘッダーを検証し、次の手順で `Sec-WebSocket-Accept` を求める。

1. `Sec-WebSocket-Key` の文字列を Base64 のまま使い、末尾に `258EAFA5-E914-47DA-95CA-C5AB0DC85B11` を連結する。
2. 連結した文字列の SHA-1 ハッシュを計算する。
3. ハッシュの20バイトを Base64 で表す。

```http
HTTP/1.1 101 Switching Protocols
Upgrade: websocket
Connection: Upgrade
Sec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=

```

要求と応答は各行を CRLF で区切り、空行でヘッダーを終える。クライアントはステータスコード 101、`Upgrade`、`Connection`、自分で計算した `Sec-WebSocket-Accept` との一致を確認する。

## 動作確認

`cargo test --locked` で [ハンドシェイク](tests/handshake.rs) と [フレーム](tests/frame.rs) をテストする。誤った `Sec-WebSocket-Accept` への対応と、101 応答に続いて届いたフレームを読み落とさないことも確認する。

[ハンドシェイクの実装](src/handshake.rs) では SHA-1 と Base64 の計算にそれぞれ `sha1` と `base64` を使う。実験用に接続先は `/ws`、通信は平文の `ws://`、同時接続は1台とした。[フレーム処理](src/lib.rs) は tcp4 と同様、本文125バイト以下の分割なしのフレームを扱う。Close は本文なし、または終了コード 1000 のみに対応する。

ハンドシェイクの手順は [RFC 6455 §4](https://www.rfc-editor.org/rfc/rfc6455.html#section-4) を参照。
