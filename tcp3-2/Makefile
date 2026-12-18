.PHONY: up server proxy client stop down

up:
	container system start
	cd .. && container build -f tcp3-2/Dockerfile -t learn-tcp3-2:local .
	container network create --internal --subnet 172.16.3.0/24 tcp3-2-net
	container run -d --name tcp3-2-server-b --network tcp3-2-net --cap-add NET_ADMIN learn-tcp3-2:local \
		sh -ec 'ifconfig eth0 172.16.3.2 netmask 255.255.255.0; exec sleep infinity'
	container run -d --name tcp3-2-proxy --network tcp3-2-net --dns 172.16.3.4 --cap-add NET_ADMIN learn-tcp3-2:local \
		sh -ec 'ifconfig eth0 172.16.3.3 netmask 255.255.255.0; exec sleep infinity'
	container run -d --name tcp3-2-client --network tcp3-2-net --cap-add NET_ADMIN learn-tcp3-2:local \
		sh -ec 'ifconfig eth0 172.16.3.4 netmask 255.255.255.0; exec dnsmasq -k -C /etc/tcp3-2-dns.conf'
	container run -d --name tcp3-2-server-a --network tcp3-2-net --cap-add NET_ADMIN learn-tcp3-2:local \
		sh -ec 'ifconfig eth0 172.16.3.5 netmask 255.255.255.0; exec sleep infinity'

server:
	container exec -d tcp3-2-server-a sh -c 'exec server a >/proc/1/fd/1 2>/proc/1/fd/2'
	container exec -d tcp3-2-server-b sh -c 'exec server b >/proc/1/fd/1 2>/proc/1/fd/2'

proxy:
	container exec -d tcp3-2-proxy sh -c 'exec proxy >/proc/1/fd/1 2>/proc/1/fd/2'

client:
	container exec tcp3-2-client client

stop:
	container exec tcp3-2-proxy start-stop-daemon --stop --oknodo --exec /usr/local/bin/proxy
	container exec tcp3-2-server-a start-stop-daemon --stop --oknodo --exec /usr/local/bin/server
	container exec tcp3-2-server-b start-stop-daemon --stop --oknodo --exec /usr/local/bin/server

down:
	container delete --force tcp3-2-client tcp3-2-proxy tcp3-2-server-a tcp3-2-server-b
	container network delete tcp3-2-net
