.PHONY: up server client ping send close stop down

up:
	container system start
	container build -t learn-tcp4:local .
	container network create --subnet 172.16.4.0/24 tcp4-net
	container run -d --name tcp4-server --network tcp4-net --cap-add NET_ADMIN learn-tcp4:local \
		sh -ec 'ifconfig eth0 172.16.4.2 netmask 255.255.255.0; exec sleep infinity'
	container run -d --name tcp4-client --network tcp4-net --cap-add NET_ADMIN learn-tcp4:local \
		sh -ec 'ifconfig eth0 172.16.4.3 netmask 255.255.255.0; \
		test -p /tmp/commands || mkfifo /tmp/commands; exec sleep infinity'

server:
	container exec -d tcp4-server sh -c 'exec server >/proc/1/fd/1 2>/proc/1/fd/2'

client:
	container exec tcp4-client sh -c '! pidof client'
	container exec -d tcp4-client sh -c 'exec client <>/tmp/commands >/proc/1/fd/1 2>/proc/1/fd/2'

# ターゲット名をクライアントに渡す。
ping send close:
	container exec tcp4-client timeout 2 sh -c 'echo $@ > /tmp/commands'

stop:
	container exec tcp4-client start-stop-daemon --stop --oknodo --exec /usr/local/bin/client
	container exec tcp4-server start-stop-daemon --stop --oknodo --exec /usr/local/bin/server

down:
	container delete --force tcp4-client tcp4-server
	container network delete tcp4-net
