# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Dennis Walter Godowsky
#
# RPM for RHEL 10 / Rocky 10 / AlmaLinux 10. Built offline from the vendored
# tarball, which carries this spec:
#   rpmbuild -ta phosphor-shot-0.1.1-vendored.tar.gz
# A package names the computer that built it; this says none.
%global _buildhost localhost
%global debug_package %{nil}
%global app_id io.github.the_cate_tech.PhosphorShot

Name:           phosphor-shot
Version:        0.1.1
Release:        1%{?dist}
Summary:        Screenshots that cover private things, and screen recording
# The programs also contain Rust crates under these licences; see THIRD-PARTY.md.
License:        GPL-3.0-or-later AND MIT AND (MIT OR Apache-2.0) AND (Unlicense OR MIT) AND (0BSD OR MIT OR Apache-2.0) AND (MIT OR Apache-2.0 OR Zlib) AND (BSD-3-Clause OR Apache-2.0) AND BSD-3-Clause
URL:            https://github.com/The-Cate-Tech/phosphor-shot
Source0:        %{url}/releases/download/v%{version}/%{name}-%{version}-vendored.tar.gz

BuildRequires:  rust >= 1.92
BuildRequires:  cargo
BuildRequires:  gcc
BuildRequires:  make
BuildRequires:  pkgconfig(gtk4) >= 4.14
BuildRequires:  pkgconfig(libadwaita-1) >= 1.5
BuildRequires:  desktop-file-utils
BuildRequires:  libappstream-glib
BuildRequires:  pkgconfig(gstreamer-1.0) >= 1.24
BuildRequires:  pkgconfig(gstreamer-video-1.0) >= 1.24
# For the self-test: reading a sample picture and a short pretend recording
BuildRequires:  tesseract
BuildRequires:  tesseract-langpack-eng
BuildRequires:  gstreamer1-plugins-good
BuildRequires:  google-noto-sans-fonts

# libfacedetection's Rust version, with its model
Provides:       bundled(libfacedetection)
Requires:       gtk4%{?_isa} >= 4.14
Requires:       libadwaita%{?_isa} >= 1.5
# GTK 4 stops at start without libGLESv2.so.2 but doesn't ask for it.
Requires:       libglvnd-gles%{?_isa}
Requires:       hicolor-icon-theme
# Reading the text
Requires:       tesseract
Requires:       tesseract-langpack-eng
# The desktop's pickers
Requires:       xdg-desktop-portal
# Recording
Requires:       pipewire-gstreamer
Requires:       gstreamer1-plugins-base
Requires:       gstreamer1-plugins-good
Recommends:     gstreamer1-plugins-bad-free
Recommends:     xdg-desktop-portal-gnome

%description
Takes screenshots, looks for email addresses, passwords, keys, phone numbers,
IP addresses, serial numbers and faces, and covers them before you save or
copy. Also records the screen; nothing in a recording is covered. Works
offline, in a window and in the terminal. No telemetry, no account.

%prep
%autosetup
cp crates/libfacedetection/LICENSE LICENSE.libfacedetection

%build
make CARGO_FLAGS="--frozen --offline"

%install
%make_install PREFIX=%{_prefix}

%check
cargo test --release --frozen --offline -p phosphor-shot
%{buildroot}%{_bindir}/phosphor-shot --selftest
desktop-file-validate %{buildroot}%{_datadir}/applications/%{app_id}.desktop
appstream-util validate-relax --nonet %{buildroot}%{_metainfodir}/%{app_id}.metainfo.xml

%files
%license LICENSE LICENSE.libfacedetection THIRD-PARTY.md TRADEMARKS.md
%doc README.md CHANGELOG.md DECISIONS.md PRIVACY.md SECURITY.md
%{_bindir}/phosphor-shot
%{_datadir}/applications/%{app_id}.desktop
%{_metainfodir}/%{app_id}.metainfo.xml
%dir %{_datadir}/phosphor
%dir %{_datadir}/phosphor/guides
%{_datadir}/phosphor/guides/phosphor-shot.md
%{_mandir}/man1/phosphor-shot.1*
%{_datadir}/icons/hicolor/*/apps/%{app_id}*

%changelog
* Fri Jan 01 2027 Dennis Walter Godowsky - 0.1.1-1
- Check for updates gives a real answer

* Wed Dec 30 2026 Dennis Walter Godowsky - 0.1.0-1
- First release
