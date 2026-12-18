# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Before 1.0.0 it follows Semantic Versioning's rule for initial development: 0.1.z are the alpha, 0.9.z the beta, and 1.0.0 is the first release.

## [Unreleased]

## [0.1.0] - 2026-12-18

### Added

- A system service that drives the DeepCool LP360's 14×14 display from boot, the same for every user, once it is turned on. It finds the PC's CPU and GPU sensors itself and loads no kernel driver.
- 25 display modes: Load, Temperature (in °C or °F) and Power, each with one reading or two; and Music, which shows the sound the PC plays as a spectrum, alone, under a reading or under one of OpenDeepCool's three emoji animations, and also the animations alone and OpenDeepCool's Dancer, who dances to the bass. In every mode the whole picture can be turned in quarter turns.
- A sound helper in each user's session, which hands the service the sound only while a Music mode is shown.
- The settings app, a GTK4 window with a live preview of the display, which changes every setting and has the Start at boot switch. It follows the current Omarchy theme live; elsewhere it uses its own dark or light theme, following the desktop's preference where the desktop reports one.
- `opendeepcool --report`, which prints what a bug report needs and sends nothing.
- The Arch package, built with makepkg from this repository's PKGBUILD. Installing it turns nothing on, and uninstalling it removes everything it installed or created.
