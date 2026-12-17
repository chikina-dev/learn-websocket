.PHONY: up server client ping send close stop down

up:
	container system start
	container build -t learn-tcp5:local .
	container network create --subnet 172.16.5.0/24 tcp5-net
	container run -d --name tcp5-server --network tcp5-net --cap-add NET_ADMIN learn-tcp5:local \
		sh -ec 'ifconfig eth0 172.16.5.2 netmask 255.255.255.0; exec sleep infinity'
	container run -d --name tcp5-client --network tcp5-net --cap-add NET_ADMIN learn-tcp5:local \
		sh -ec 'ifconfig eth0 172.16.5.3 netmask 255.255.255.0; \
		test -p /tmp/commands || mkfifo /tmp/commands; exec sleep infinity'

server:
	container exec -d tcp5-server sh -c 'exec server >/proc/1/fd/1 2>/proc/1/fd/2'

client:
	container exec tcp5-client sh -c '! pidof client'
	container exec -d tcp5-client sh -c 'exec client <>/tmp/commands >/proc/1/fd/1 2>/proc/1/fd/2'

# ターゲット名をクライアントに渡す。
ping send close:
	container exec tcp5-client timeout 2 sh -c 'echo $@ > /tmp/commands'

stop:
	container exec tcp5-client start-stop-daemon --stop --oknodo --exec /usr/local/bin/client
	container exec tcp5-server start-stop-daemon --stop --oknodo --exec /usr/local/bin/server

down:
	container delete --force tcp5-client tcp5-server
	container network delete tcp5-net
