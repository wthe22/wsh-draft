# Write a systemd service file for each app, from one template.
#
#   wsh units.sh
#   wsh units.sh --out /etc/systemd/system

struct App {
    field name: str
    field port: int
    field keep_alive: bool = true        # start it again after a crash
}

set apps = [
    $App(name: shop, port: 3000),
    $App(name: blog, port: 4000),
    $App(name: report, port: 5000, keep_alive: false),
]

# Write a service file for each app.
fn main(
    out: path = units,                   # the folder to write them in
) {
    mkdir -p $out
    for app in $apps {
        set file = $out.join($"{app.name}.service")
        $(unit $app) > $file             # the text unit gives, written to the file
        echo Wrote $file
    }
    # Not `unit $app > $file`: that writes what unit prints, which is nothing. unit gives its text.

    set now = $(datetime)
    echo $"{now}: wrote {apps.len()} units" >> $out.join("history.log")      # >> adds to the end
}

# The service file for one app.
fn unit(app: App) -> str {
    set restart = $[if $app.keep_alive { "always" } else { "no" }]
    return $"""
        [Unit]
        Description={app.name} on port {app.port}
        After=network.target

        [Service]
        WorkingDirectory=/srv/{app.name}
        ExecStart=/usr/bin/node server.js
        Environment=PORT={app.port}
        Restart={restart}

        [Install]
        WantedBy=multi-user.target
        """
}

# units/report.service:
#   [Unit]
#   Description=report on port 5000
#   After=network.target
#
#   [Service]
#   WorkingDirectory=/srv/report
#   ExecStart=/usr/bin/node server.js
#   Environment=PORT=5000
#   Restart=no
#
#   [Install]
#   WantedBy=multi-user.target
