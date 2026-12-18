# tcp3-2 — HTTP キャッシュのキーと DNS

同じ `/script.js` を2つのサイトから取得すると、プロキシはどちらの応答を返すのか。HTTP のリクエスト行と Host からキーを組み立て、DNS で転送先を解決する。B で WebSocket を使った後にもう一度 HTTP で読み、3件の内容を照合する。

## 実行

初回は `tcp3-2/` で順に実行する。ビルドには同じリポジトリの [tcp5](../tcp5) を使う。

```sh
make up
make server
make proxy
```

起動後はプロキシのインターフェースで Wireshark のキャプチャを開始し、以下を実行する。

```sh
make client
container logs tcp3-2-proxy
```

再実験は `make client` だけでよい。`make stop` はプロキシと配信元のプログラムを停止する。DNS はコンテナと一緒に動作し、`make down` で4台と専用ネットワークを削除する。

## 4台の役割

| 役割 | コンテナ | アドレス |
| --- | --- | --- |
| 正規サイト A | tcp3-2-server-a | target.test → 172.16.3.5:80 |
| 攻撃者役 B | tcp3-2-server-b | attacker.test → 172.16.3.2:80 |
| HTTP プロキシ | tcp3-2-proxy | 172.16.3.3:8080 |
| クライアント兼 DNS サーバー | tcp3-2-client | 172.16.3.4、DNS はポート 53 |

Apple Container の内部ネットワーク `172.16.3.0/24` に閉じた実験。プロキシの DNS サーバーは `--dns 172.16.3.4` で指定する。[dnsmasq.conf](dnsmasq.conf) の A レコードを使い、外部への問い合わせは転送しない。Mac の DNS 設定は変えない。

## キーと転送先の決まり方

[Request::parse と cache_key](src/lib.rs) は HTTP/1.1 の GET 要求から Host とリクエスト先を取り出す。ホスト名は小文字にし、既定ポートの `:80` は省く。パスとクエリはそのまま使う。

```http
GET /script.js HTTP/1.1
Host: target.test
```

この要求のキーは `GET http://target.test/script.js` になる。[プロキシ](src/bin/proxy.rs) は同じキーで HashMap の検索と保存を行う。HTTP のキャッシュキーと DNS で得る接続先は別々に確認できる。

| キャッシュキー | 初回の取得先 |
| --- | --- |
| `GET http://target.test/script.js` | A |
| `GET http://attacker.test/script.js` | B |
| `GET http://target.test/other.js` | A |

1. [クライアント](src/bin/client.rs) は最初の3件に `Cache-Control: no-cache` を付け、毎回配信元から取得する。プロキシは Host を名前解決し、応答を60秒間保存する。
2. B の `/ws` に接続する。101 応答後は WebSocket の通信を中継する。この処理は HTTP キャッシュに書き込まない。
3. 最初の3件を別の TCP 接続で再度読み、すべてが `X-Cache: HIT` で、本文が要求したサイトとパスに一致することを検証する。ヒット時には DNS 問い合わせも配信元への接続も発生しない。

実験の対象は上記2ホストの HTTP GET、`/script.js` と `/other.js`、および B の `/ws`。キャッシュ対象は教材の配信元が返す `200 OK` かつ `Cache-Control: max-age=60` の応答に限定している。

## Wireshark での確認

[実測キャプチャ](demo.pcapng) の表示フィルターに `dns || http || websocket` を指定する。

| パケット番号 | 観察すること |
| --- | --- |
| 4、6〜9、13、19 | A の要求、DNS の問い合わせと応答、解決した IP への転送、MISS |
| 28、30〜33、37、43 | 同じパスで Host が B に変わり、DNS が別の IP を返す |
| 52、61、67 | A の別パスも独立した項目になる |
| 76、87、89、90、93 | B への Upgrade、HTTP 101、WebSocket Text |
| 108〜130 | 110、120、130番が HIT。プロキシとクライアントの間だけで完結する |

## 論文との違い

[Huang らの論文の図2](https://www.ieee-security.org/TC/W2SP/2011/papers/websocket.pdf#page=5) では、透過プロキシが転送に用いる元の宛先 IP と、キャッシュに用いる HTTP の Host が食い違う。ここではクライアントがプロキシに直接接続し、プロキシが同じ Host をキャッシュキーと DNS 問い合わせの両方に使う。実験で確認できるのは、配信元が分離され、101 以降のデータが HTTP キャッシュに混ざらない動作。キャッシュ汚染は発生させていない。
