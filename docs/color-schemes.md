# RTAIL Color Schemes Reference

## Purpose

This document catalogs all 50+ predefined color schemes in RTAIL and provides guidance for creating custom color schemes. Color schemes use regex patterns to colorize log lines based on content.

---

## Quick Start

### Using Predefined Schemes

```bash
# Apply syslog color scheme
rtail --color-scheme syslog /var/log/syslog

# Apply to all files
rtail --color-scheme-all apache /var/log/apache2/*.log

# Auto-detect by filename
rtail --color-scheme auto /var/log/syslog /var/log/apache2/access.log
```

### Listing Available Schemes

```bash
# List all schemes
rtail --list-color-schemes

# Show scheme details
rtail --show-color-scheme syslog
```

---

## Predefined Color Schemes Catalog

### System & Kernel Logs

#### 1. syslog

**Description**: Standard syslog format (rsyslog, syslog-ng)

**Pattern Examples**:
- `ERROR|error|CRITICAL|critical|ALERT|alert|EMERG|emerg` → Red (bold)
- `WARN|warning` → Yellow
- `INFO|info|NOTICE|notice` → Green
- `DEBUG|debug` → Cyan
- Timestamps → Blue

**Usage**:
```bash
rtail --color-scheme syslog /var/log/syslog
```

---

#### 2. kern

**Description**: Kernel messages (dmesg, /var/log/kern.log)

**Pattern Examples**:
- `Oops|BUG|WARNING|panic` → Red (bold)
- `usb|pci|cpu|memory` → Cyan
- `\[ *\d+\.\d+\]` (timestamp) → Blue

**Usage**:
```bash
rtail --color-scheme kern /var/log/kern.log
```

---

#### 3. auth

**Description**: Authentication logs (ssh, sudo, login)

**Pattern Examples**:
- `Failed|failure|FAILED` → Red
- `Accepted|SUCCESS|success` → Green
- `session opened|session closed` → Cyan
- `sudo:` → Yellow
- `sshd\[` → Magenta

**Usage**:
```bash
rtail --color-scheme auth /var/log/auth.log
```

---

### Web Servers

#### 4. apache_access

**Description**: Apache access logs (combined format)

**Pattern Examples**:
- `" [45]\d\d "` (4xx, 5xx errors) → Red
- `" 3\d\d "` (redirects) → Yellow
- `" 2\d\d "` (success) → Green
- IP addresses → Cyan
- User agents → Dim

**Usage**:
```bash
rtail --color-scheme apache_access /var/log/apache2/access.log
```

---

#### 5. apache_error

**Description**: Apache error logs

**Pattern Examples**:
- `\[error\]` → Red
- `\[warn\]` → Yellow
- `\[notice\]` → Green
- `\[debug\]` → Cyan

**Usage**:
```bash
rtail --color-scheme apache_error /var/log/apache2/error.log
```

---

#### 6. nginx_access

**Description**: Nginx access logs

**Pattern Examples**:
- Status codes colored like apache_access
- Request methods (GET, POST, etc.) → Magenta
- Timing values → Yellow

**Usage**:
```bash
rtail --color-scheme nginx_access /var/log/nginx/access.log
```

---

#### 7. nginx_error

**Description**: Nginx error logs

**Pattern Examples**:
- `\[emerg\]` → Red (bold)
- `\[alert\]|[crit\]` → Red
- `\[error\]` → Red
- `\[warn\]` → Yellow

**Usage**:
```bash
rtail --color-scheme nginx_error /var/log/nginx/error.log
```

---

### Databases

#### 8. mysql

**Description**: MySQL/MariaDB logs

**Pattern Examples**:
- `ERROR|error` → Red
- `Warning|warning` → Yellow
- `Note|note` → Cyan
- SQL keywords (SELECT, INSERT, UPDATE, DELETE) → Magenta

**Usage**:
```bash
rtail --color-scheme mysql /var/log/mysql/error.log
```

---

#### 9. postgresql

**Description**: PostgreSQL logs

**Pattern Examples**:
- `FATAL|PANIC` → Red (bold)
- `ERROR` → Red
- `WARNING` → Yellow
- `LOG|INFO` → Green
- `DEBUG` → Cyan
- SQL statements → Magenta

**Usage**:
```bash
rtail --color-scheme postgresql /var/log/postgresql/postgresql-main.log
```

---

#### 10. mongodb

**Description**: MongoDB logs

**Pattern Examples**:
- `F ` (Fatal) → Red (bold)
- `E ` (Error) → Red
- `W ` (Warning) → Yellow
- `I ` (Info) → Green
- `D ` (Debug) → Cyan

**Usage**:
```bash
rtail --color-scheme mongodb /var/log/mongodb/mongod.log
```

---

### Application Servers

#### 11. tomcat

**Description**: Apache Tomcat logs

**Pattern Examples**:
- `SEVERE` → Red
- `WARNING` → Yellow
- `INFO` → Green
- `FINE|FINER|FINEST` → Cyan

---

#### 12. wildfly

**Description**: WildFly/JBoss logs

**Pattern Examples**:
- `FATAL|ERROR` → Red
- `WARN` → Yellow
- `INFO` → Green
- `DEBUG|TRACE` → Cyan

---

### Programming Languages

#### 13. python

**Description**: Python application logs (standard logging module)

**Pattern Examples**:
- `CRITICAL` → Red (bold)
- `ERROR` → Red
- `WARNING` → Yellow
- `INFO` → Green
- `DEBUG` → Cyan
- Tracebacks → Red

**Usage**:
```bash
rtail --color-scheme python app.log
```

---

#### 14. java

**Description**: Java application logs (Log4j, Logback, JUL)

**Pattern Examples**:
- `FATAL|SEVERE` → Red (bold)
- `ERROR` → Red
- `WARN|WARNING` → Yellow
- `INFO` → Green
- `DEBUG|FINE|FINER` → Cyan
- Stack traces → Red

---

#### 15. nodejs

**Description**: Node.js application logs

**Pattern Examples**:
- `Error:|error:` → Red
- `warn:|warning:` → Yellow
- `info:` → Green
- `debug:` → Cyan

---

### Containers & Orchestration

#### 16. docker

**Description**: Docker daemon logs

**Pattern Examples**:
- `level=error` → Red
- `level=warning` → Yellow
- `level=info` → Green
- `level=debug` → Cyan
- Container IDs → Magenta

**Usage**:
```bash
rtail --color-scheme docker /var/log/docker.log
# Or for container logs:
rtail --command "docker logs -f mycontainer" --color-scheme docker
```

---

#### 17. kubernetes

**Description**: Kubernetes component logs

**Pattern Examples**:
- `E\d{4}` (Error) → Red
- `W\d{4}` (Warning) → Yellow
- `I\d{4}` (Info) → Green
- Pod names → Cyan
- Namespaces → Magenta

---

### Mail Servers

#### 18. postfix

**Description**: Postfix mail server logs

**Pattern Examples**:
- `reject|blocked|denied` → Red
- `warning` → Yellow
- `status=sent` → Green
- `status=deferred` → Yellow
- Email addresses → Cyan

**Usage**:
```bash
rtail --color-scheme postfix /var/log/mail.log
```

---

#### 19. sendmail

**Description**: Sendmail logs

**Pattern Examples**:
- `reject|Reject` → Red
- `warning|Warning` → Yellow
- `from=|to=` → Cyan
- Message IDs → Magenta

---

### Network Services

#### 20. ssh

**Description**: SSH daemon logs

**Pattern Examples**:
- `Failed|failure` → Red
- `Accepted|success` → Green
- `Invalid|illegal` → Red
- `publickey|password` → Cyan
- IP addresses → Yellow

**Usage**:
```bash
rtail --color-scheme ssh /var/log/auth.log
```

---

#### 21. bind

**Description**: BIND DNS server logs

**Pattern Examples**:
- `error|ERROR` → Red
- `warning|WARNING` → Yellow
- `info|INFO` → Green
- `debug` → Cyan
- Query/response → Magenta

---

#### 22. squid

**Description**: Squid proxy logs

**Pattern Examples**:
- `TCP_MISS|TCP_DENIED` → Red
- `TCP_HIT` → Green
- `TCP_REFRESH` → Cyan
- HTTP methods → Magenta

---

### Security & Monitoring

#### 23. iptables

**Description**: iptables firewall logs

**Pattern Examples**:
- `DROP|REJECT` → Red
- `ACCEPT` → Green
- `IN=|OUT=` → Cyan
- Source/dest IPs → Yellow

---

#### 24. fail2ban

**Description**: Fail2ban logs

**Pattern Examples**:
- `Ban|banned` → Red
- `Unban|unbanned` → Green
- `Found|WARNING` → Yellow
- IP addresses → Cyan

---

#### 25. snort

**Description**: Snort IDS logs

**Pattern Examples**:
- `\[Priority: 1\]` → Red (bold)
- `\[Priority: 2\]` → Red
- `\[Priority: 3\]` → Yellow
- Protocol info → Cyan

---

### Build & CI/CD

#### 26. jenkins

**Description**: Jenkins build logs

**Pattern Examples**:
- `FAILURE|FAILED|ERROR` → Red
- `UNSTABLE|WARNING` → Yellow
- `SUCCESS|SUCCESSFUL` → Green
- Build numbers → Cyan

---

#### 27. gitlab_ci

**Description**: GitLab CI logs

**Pattern Examples**:
- `ERROR|Failed` → Red
- `WARNING|Warning` → Yellow
- `Running|Success` → Green
- Job names → Magenta

---

#### 28. github_actions

**Description**: GitHub Actions logs

**Pattern Examples**:
- `##[error]` → Red
- `##[warning]` → Yellow
- `##[group]` → Cyan
- `Run |✓` → Green

---

### Cloud Providers

#### 29. aws_cloudtrail

**Description**: AWS CloudTrail logs

**Pattern Examples**:
- `errorCode|errorMessage` → Red
- `ConsoleLogin` → Yellow
- Resource ARNs → Cyan

---

#### 30. aws_cloudwatch

**Description**: AWS CloudWatch logs

**Pattern Examples**:
- `ERROR|Error` → Red
- `WARN|Warning` → Yellow
- `INFO|Info` → Green
- Request IDs → Cyan

---

#### 31. gcp

**Description**: Google Cloud Platform logs

**Pattern Examples**:
- `severity: ERROR|CRITICAL|ALERT|EMERGENCY` → Red
- `severity: WARNING` → Yellow
- `severity: INFO|NOTICE` → Green
- `severity: DEBUG` → Cyan

---

#### 32. azure

**Description**: Microsoft Azure logs

**Pattern Examples**:
- `"level":"Error"` → Red
- `"level":"Warning"` → Yellow
- `"level":"Information"` → Green
- Resource IDs → Cyan

---

### Structured Logs

#### 33. json

**Description**: JSON-formatted logs

**Pattern Examples**:
- `"level":"error"|"ERROR"` → Red
- `"level":"warn"|"WARN"` → Yellow
- `"level":"info"|"INFO"` → Green
- `"level":"debug"|"DEBUG"` → Cyan
- Keys → Cyan
- Values → White

**Usage**:
```bash
rtail --color-scheme json app.log
```

---

#### 34. logfmt

**Description**: Logfmt/key=value logs

**Pattern Examples**:
- `level=error` → Red
- `level=warn` → Yellow
- `level=info` → Green
- `level=debug` → Cyan
- Keys → Cyan

---

### Message Queues

#### 35. rabbitmq

**Description**: RabbitMQ logs

**Pattern Examples**:
- `=ERROR REPORT====` → Red
- `=WARNING REPORT===` → Yellow
- `=INFO REPORT====` → Green
- Connection/channel info → Cyan

---

#### 36. kafka

**Description**: Apache Kafka logs

**Pattern Examples**:
- `ERROR` → Red
- `WARN` → Yellow
- `INFO` → Green
- `DEBUG|TRACE` → Cyan
- Topic names → Magenta

---

### Miscellaneous

#### 37. cron

**Description**: Cron job logs

**Pattern Examples**:
- `ERROR|error|failed` → Red
- `warning|WARN` → Yellow
- `CRON\[` → Cyan
- Job commands → Magenta

---

#### 38. audit

**Description**: Linux audit logs (auditd)

**Pattern Examples**:
- `type=AVC|type=SELINUX` → Red
- `denied` → Red
- `granted` → Green
- `auid=` → Cyan

---

#### 39. systemd

**Description**: systemd journal logs

**Pattern Examples**:
- `Failed|failed|error` → Red
- `warning|warn` → Yellow
- `Started|Stopped` → Green
- Unit names (*.service) → Magenta

---

#### 40. strace

**Description**: System call traces

**Pattern Examples**:
- `= -1 E` (errors) → Red
- `= \d+` (success) → Green
- System call names → Cyan
- File paths → Yellow

---

### Application-Specific

#### 41. magento

**Description**: Magento e-commerce logs

**Pattern Examples**:
- `CRITICAL|ALERT|EMERGENCY` → Red
- `ERROR` → Red
- `WARNING` → Yellow
- `INFO|NOTICE` → Green

---

#### 42. wordpress

**Description**: WordPress logs

**Pattern Examples**:
- `PHP Fatal error` → Red (bold)
- `PHP Warning` → Yellow
- `PHP Notice` → Cyan

---

#### 43. drupal

**Description**: Drupal CMS logs

**Pattern Examples**:
- `Emergency|Alert|Critical|Error` → Red
- `Warning` → Yellow
- `Notice|Info` → Green
- `Debug` → Cyan

---

## Full Scheme List

### Complete Catalog (50+ schemes)

1. syslog
2. kern
3. auth
4. apache_access
5. apache_error
6. nginx_access
7. nginx_error
8. mysql
9. postgresql
10. mongodb
11. tomcat
12. wildfly
13. python
14. java
15. nodejs
16. docker
17. kubernetes
18. postfix
19. sendmail
20. ssh
21. bind
22. squid
23. iptables
24. fail2ban
25. snort
26. jenkins
27. gitlab_ci
28. github_actions
29. aws_cloudtrail
30. aws_cloudwatch
31. gcp
32. azure
33. json
34. logfmt
35. rabbitmq
36. kafka
37. cron
38. audit
39. systemd
40. strace
41. magento
42. wordpress
43. drupal
44. elasticsearch
45. haproxy
46. redis
47. memcached
48. varnish
49. lighttpd
50. asterisk
51. freeswitch
52. openvpn
53. dhcpd
54. ntp
55. samba

---

## TOML Schema for Color Schemes

### Basic Structure

```toml
[color_scheme.scheme_name]

[[color_scheme.scheme_name.patterns]]
pattern = "regex pattern"
match_type = "full_line"  # or "substring"
foreground = "red"
background = "black"  # optional
bold = true  # optional
underline = false  # optional
italic = false  # optional
priority = 0  # optional, lower = higher priority
```

### Complete Example

```toml
[color_scheme.custom_app]

# Critical errors - red, bold
[[color_scheme.custom_app.patterns]]
pattern = "CRITICAL|FATAL|EMERGENCY"
match_type = "full_line"
foreground = "red"
bold = true
priority = 0

# Errors - red
[[color_scheme.custom_app.patterns]]
pattern = "ERROR|error|Error"
match_type = "full_line"
foreground = "red"
priority = 1

# Warnings - yellow
[[color_scheme.custom_app.patterns]]
pattern = "WARN|WARNING|warning"
match_type = "full_line"
foreground = "yellow"
priority = 2

# Info - green
[[color_scheme.custom_app.patterns]]
pattern = "INFO|info"
match_type = "full_line"
foreground = "green"
priority = 3

# Debug - cyan
[[color_scheme.custom_app.patterns]]
pattern = "DEBUG|debug"
match_type = "full_line"
foreground = "cyan"
priority = 4

# Timestamps - blue (substring only)
[[color_scheme.custom_app.patterns]]
pattern = "\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}"
match_type = "substring"
foreground = "blue"
priority = 10

# IP addresses - magenta (substring)
[[color_scheme.custom_app.patterns]]
pattern = "\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}"
match_type = "substring"
foreground = "magenta"
priority = 10
```

---

## Color Options

### Named Colors

**Basic (16 colors)**:
- `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white`
- `bright_black` (gray), `bright_red`, `bright_green`, `bright_yellow`, `bright_blue`, `bright_magenta`, `bright_cyan`, `bright_white`

**Extended (256 colors)**: Use color index 0-255
```toml
foreground = { index = 208 }  # Orange
```

**Truecolor (24-bit RGB)**:
```toml
foreground = { rgb = [255, 128, 0] }  # Custom orange
background = { rgb = [30, 30, 30] }  # Dark gray
```

### Attributes

```toml
bold = true         # Heavier font weight
underline = true    # Underlined text
italic = true       # Italic/slanted text
dim = true          # Reduced intensity
reverse = true      # Swap foreground/background
blink = true        # Blinking text (rarely supported)
```

---

## Creating Custom Schemes

### Step 1: Analyze Log Format

Look at your log file and identify patterns:

```
2025-01-27 10:30:00 ERROR [module.function:123] Database connection failed
2025-01-27 10:30:01 WARN [module.function:456] Retrying connection
2025-01-27 10:30:02 INFO [module.function:789] Connection established
```

Key patterns:
- Timestamp: `\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}`
- Level: `ERROR|WARN|INFO`
- Module: `\[[\w.]+:\d+\]`
- Message: Everything else

### Step 2: Define Color Rules

```toml
[color_scheme.myapp]

# Errors - red, bold
[[color_scheme.myapp.patterns]]
pattern = " ERROR "
match_type = "full_line"
foreground = "red"
bold = true
priority = 0

# Warnings - yellow
[[color_scheme.myapp.patterns]]
pattern = " WARN "
match_type = "full_line"
foreground = "yellow"
priority = 1

# Info - green
[[color_scheme.myapp.patterns]]
pattern = " INFO "
match_type = "full_line"
foreground = "green"
priority = 2

# Timestamp - blue (substring)
[[color_scheme.myapp.patterns]]
pattern = "^\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}"
match_type = "substring"
foreground = "blue"
priority = 10

# Module/function - cyan (substring)
[[color_scheme.myapp.patterns]]
pattern = "\[[\w.]+:\d+\]"
match_type = "substring"
foreground = "cyan"
priority = 10
```

### Step 3: Test the Scheme

```bash
# Test with your app logs
rtail --color-scheme myapp /var/log/myapp.log

# Or include in config
cat >> ~/.config/rtail/config.toml <<'EOF'
# ... (paste scheme definition above)

[[source]]
type = "file"
path = "/var/log/myapp.log"
color_scheme = "myapp"
EOF

rtail --config ~/.config/rtail/config.toml
```

### Step 4: Refine

- Adjust regex patterns if colors not applying correctly
- Add more specific patterns for edge cases
- Use priority to control which pattern wins for overlapping matches
- Test with real log data

---

## Converting Legacy Schemes

### From multitail.conf

**Legacy format**:
```
colorscheme:myscheme
cs_re:^.* ERROR.*:red,black,bold
cs_re:^.* WARN.*:yellow,black
cs_re:^.* INFO.*:green,black
```

**Converted TOML**:
```toml
[color_scheme.myscheme]

[[color_scheme.myscheme.patterns]]
pattern = "^.* ERROR.*"
match_type = "full_line"
foreground = "red"
background = "black"
bold = true

[[color_scheme.myscheme.patterns]]
pattern = "^.* WARN.*"
match_type = "full_line"
foreground = "yellow"
background = "black"

[[color_scheme.myscheme.patterns]]
pattern = "^.* INFO.*"
match_type = "full_line"
foreground = "green"
background = "black"
```

### Using Conversion Tool

```bash
# Automatic conversion
rtail --convert-config ~/.multitailrc > ~/.config/rtail/config.toml

# The tool preserves all color schemes
```

---

## Best Practices

### Pattern Design

1. **Start specific, then general**: Match critical patterns first with high priority (0)
2. **Use anchors**: `^` for start of line, `$` for end of line
3. **Escape special chars**: `\.`, `\[`, `\]`, `\(`, `\)`, etc.
4. **Test regex**: Use https://regex101.com/ to test patterns

### Color Selection

1. **Severity-based colors**:
   - Critical/Fatal/Emergency → Red (bold)
   - Error → Red
   - Warning → Yellow
   - Info/Notice → Green
   - Debug/Trace → Cyan

2. **Metadata colors**:
   - Timestamps → Blue
   - IPs/hostnames → Magenta
   - File paths → Yellow
   - PIDs/IDs → Cyan

3. **Accessibility**: Use high-contrast colors, avoid relying solely on color

### Performance

1. **Minimize regex complexity**: Complex patterns slow down filtering
2. **Use simple patterns**: `ERROR` faster than `E{2}R{2}O{1}R{1}`
3. **Limit number of rules**: 10-20 rules per scheme is reasonable

---

## Troubleshooting

### Colors Not Applying

**Issue**: Log lines not colored

**Check**:
1. Verify pattern matches: `echo "test line" | grep -E "pattern"`
2. Check priority order (lower number = higher priority)
3. Ensure `match_type` is correct (`full_line` vs `substring`)

---

### Wrong Colors

**Issue**: Line colored incorrectly

**Check**:
1. Multiple patterns matching? First match (lowest priority) wins
2. Check pattern specificity
3. Test pattern in isolation

---

### Performance Issues

**Issue**: Slow rendering with color scheme

**Check**:
1. Simplify regex patterns
2. Reduce number of rules
3. Use substring matching only where needed

---

## Contributing Schemes

Have a useful color scheme? Share it!

1. **Fork the repo**: https://github.com/yourusername/rtail
2. **Add scheme**: `crates/rtail-filter/src/schemes/your_scheme.toml`
3. **Document it**: Add entry to this file
4. **Test it**: Provide example log lines
5. **Pull request**: https://github.com/yourusername/rtail/pulls

---

## References

- **Regex syntax**: https://docs.rs/regex/latest/regex/#syntax
- **TOML format**: https://toml.io/
- **Terminal colors**: https://en.wikipedia.org/wiki/ANSI_escape_code#Colors
- **Accessibility**: https://webaim.org/resources/contrastchecker/

---

## Feedback

Suggestions for new schemes or improvements to existing ones?

- **File an issue**: https://github.com/yourusername/rtail/issues
- **Start a discussion**: https://github.com/yourusername/rtail/discussions
- **Edit this doc**: https://github.com/yourusername/rtail/edit/main/docs/color-schemes.md
