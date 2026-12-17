# tcp3-2 — 配信元とキャッシュの保存先が食い違うとき

同じ `b.test/script.js` を2回読む。1回目は配信元 B の `BANANA` が返る。2回目には、切り替え後のデータを HTTP 応答と誤認した側だけが配信元 A の `APPLE` を返す。両方のキャッシュで Host とパスは同じまま、保存した値の出所だけが変わる。

## 構成

```text
                                         ┌── A  172.16.3.5:9000  APPLE
Client 172.16.3.4 ── Proxy 172.16.3.3:8080 ┤
                                         └── B  172.16.3.2:9000  BANANA
```

Apple Container の内部ネットワーク `tcp3-2-net` 上に4台を置く。[プロキシ](src/bin/proxy.rs) は TCP ソケットの `peer_addr()` から配信元の IP を取得する。この実験では A と B に別々の固定 IP を割り当てている。

## 実行

初回は `tcp3-2/` で順に実行する。`make up` はコンテナとネットワークを用意し、`make server` で配信元2台のプログラムを起動する。

```sh
make up
make server
make proxy
```

起動後はプロキシのインターフェースでキャプチャを始めてから、次のコマンドを実行する。

```sh
make client
container logs tcp3-2-proxy
```

[クライアント](src/bin/client.rs) は次の4回の通信をそれぞれ別の TCP 接続で行う。プロキシは接続をまたいで結果を保持する。`make client` を再実行すると最初の操作で両方の値が元に戻る。

| 操作 | 配信元との通信 | 誤認した場合（misread） | 照合した場合（checked） |
| --- | --- | --- | --- |
| BASELINE | B から通常の記録を取得 | BANANA | BANANA |
| READ | なし | BANANA | BANANA |
| REPLAY | A から切り替え後の記録を取得 | APPLE | BANANA |
| READ | なし | APPLE | BANANA |

`make stop` でプロキシと配信元のプログラムを停止する。`make down` で4台と専用ネットワークを削除する。

## Wireshark で見る箇所

[実測キャプチャ](demo.pcapng) を開き、表示フィルターに `tcp.len > 0` を指定する。

- **9番** — B（`172.16.3.2`）から `BANANA` が届く。
- **24番** — 最初の読み出し。両方とも B の値を返す。
- **37番** — 送信元 IP は A（`172.16.3.5`）。データ内のラベルは `b.test/script.js` になっている。
- **50〜52番** — 新しい接続から同じ項目を読む。配信元への問い合わせはなく、誤認側だけが A の値を返す。

## 論文との対応

[Huang らの論文の図2](https://www.ieee-security.org/TC/W2SP/2011/papers/websocket.pdf#page=5) を参考に、配信元と保存先の取り違えが後の読み出しに及ぼす影響を観察する。

[配信元](src/bin/server.rs) は固定の教材データを返す。`SWITCH` はプロトコル切り替え、`DATA` の `label` は誤認したリソース名を表す。実際の HTTP Upgrade や WebSocket の解析は行わず、誤認した時点を固定の記録で表現している。`script.js` は項目名で、JavaScript は実行しない。

照合側が受け入れるのは切り替え前に B から受け取った通常の記録だけ。IP による判定はこの閉じた実験用で、一般の Web サイトの認証には使えない。
