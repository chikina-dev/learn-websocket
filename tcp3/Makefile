.PHONY: up server client send stop down

up:
	container system start
	container build -t learn-tcp3:local .
	container network create --subnet 172.16.2.0/24 tcp3-net
	container run -d --name tcp3-server --network tcp3-net --cap-add NET_ADMIN learn-tcp3:local \
		sh -ec 'ifconfig eth0 172.16.2.2 netmask 255.255.255.0; exec sleep infinity'
	container run -d --name tcp3-client --network tcp3-net --cap-add NET_ADMIN learn-tcp3:local \
		sh -ec 'ifconfig eth0 172.16.2.3 netmask 255.255.255.0; \
		test -p /tmp/send || mkfifo /tmp/send; exec sleep infinity'

server:
	container exec -d tcp3-server sh -c 'exec server >/proc/1/fd/1 2>/proc/1/fd/2'

client:
	container exec tcp3-client sh -c '! pidof client'
	container exec -d tcp3-client sh -c 'exec client <>/tmp/send 2>/proc/1/fd/2'

# 空行でクライアントに送信を指示する。
send:
	container exec tcp3-client timeout 2 sh -c 'echo > /tmp/send'

stop:
	container exec tcp3-client start-stop-daemon --stop --oknodo --exec /usr/local/bin/client
	container exec tcp3-server start-stop-daemon --stop --oknodo --exec /usr/local/bin/server

down:
	container delete --force tcp3-client tcp3-server
	container network delete tcp3-net
