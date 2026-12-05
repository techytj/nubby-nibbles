# Repackages the files staged by packaging/build.sh (the game is already built).
%global debug_package %{nil}

Name:           nubby-nibbles
Version:        %{pkgversion}
Release:        1%{?dist}
Summary:        Neon maze-chase arcade game starring Nubby
License:        MIT
URL:            https://github.com/techytj/nubby-nibbles
Requires:       alsa-lib
Requires:       libX11
Requires:       libXi
Requires:       libglvnd-glx

%description
Guide Nubby through neon mazes, eat every dot, grab power pills to turn the
tables on the four chasers, and earn your karate belts. Classic mode has fixed
mazes; Random mode builds a new maze every level. Plays with keyboard, touch,
or an Xbox / PlayStation controller, with Arcade and Rock sound themes.

%install
cp -a %{stage}/. %{buildroot}/

%files
%{_bindir}/nubby-nibbles
%{_datadir}/applications/nubby-nibbles.desktop
%{_datadir}/icons/hicolor/*/apps/nubby-nibbles.png
%{_docdir}/nubby-nibbles/
%{_datadir}/licenses/nubby-nibbles/
