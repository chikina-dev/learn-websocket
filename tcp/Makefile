.PHONY: up send down

up:
	container system start
	container build -t learn-tcp:local .
	container network create --subnet 172.16.0.0/24 tcp-net
	container run -d --name tcp-server --network tcp-net --cap-add NET_ADMIN learn-tcp:local \
		sh -c 'ifconfig eth0 172.16.0.2 netmask 255.255.255.0 && exec server'
	container run -d --name tcp-client --network tcp-net --cap-add NET_ADMIN learn-tcp:local \
		sh -c 'ifconfig eth0 172.16.0.3 netmask 255.255.255.0 && exec sleep infinity'

send:
	container exec tcp-client client

down:
	container delete --force tcp-client tcp-server
	container network delete tcp-net
