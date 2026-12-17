.PHONY: up send down

up:
	container system start
	container build -t learn-tcp2:local .
	container network create --subnet 172.16.1.0/24 tcp2-net
	container run -d --name tcp2-server --network tcp2-net --cap-add NET_ADMIN learn-tcp2:local \
		sh -c 'ifconfig eth0 172.16.1.2 netmask 255.255.255.0 && exec server'
	container run -d --name tcp2-client --network tcp2-net --cap-add NET_ADMIN learn-tcp2:local \
		sh -ec 'ifconfig eth0 172.16.1.3 netmask 255.255.255.0; \
		test -p /tmp/send || mkfifo /tmp/send; exec client <>/tmp/send'

# 空行でクライアントに送信を指示する。
send:
	container exec tcp2-client sh -c 'echo > /tmp/send'

down:
	container delete --force tcp2-client tcp2-server
	container network delete tcp2-net
