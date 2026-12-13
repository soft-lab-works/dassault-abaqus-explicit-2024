<h1 align="center">Dassault Abaqus Explicit 2024 - Explicit Dynamics Solver for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1668b0?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Dassault Abaqus Explicit 2024 - explicit dynamics, nonlinear simulation, coupled analysis, impact modeling</i></p>

<p align="center"><img src="./assets/cover.png" alt="Dassault Abaqus Explicit 2024 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Quick Setup for Windows</h2>

<p align="center">
  <a href="https://soft-lab-works.github.io/dassault-abaqus-explicit-2024/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* Nonlinear explicit dynamics solver for impact, crash, and coupled mechanical events in one Windows desktop app.
* Open a sample model, pick a step, and submit the job from the job manager.
* Abaqus launches the analysis, writes the ODB, and the results appear in Visualization.

## First 3 clicks

1. Click File > Open and select a sample model from the `samples` folder to load geometry.
2. Switch to the Step module and click Create Step to choose an Explicit dynamic step.
3. Click Job > Create, name the job, then click Submit to start the solve.
​
## Keyboard shortcuts
​
| Shortcut | Action |
|---|---|
| Ctrl+N | Create new model database |
| Ctrl+O | Open existing model database |
| Ctrl+S | Save current model database |
| Ctrl+Shift+S | Save model database as new file |
| F3 | Toggle between modules and model tree |
| Ctrl+K | Open command line interface |
| Ctrl+J | Open job manager |
| F5 | Refresh model tree view |
| Ctrl+R | Write input file for current job |
| Ctrl+Shift+J | Monitor running job status |

## Next steps

* **Set the scratch directory** - Point the job scratch folder to a fast local drive to speed up large explicit runs.
* **Tune mass scaling** - Adjust semi-automatic mass scaling in the step editor to control stable time increment.
* **Review energy history** - Plot ALLKE and ALLIE in Visualization to confirm the explicit solution stayed stable.

## FAQ
​
### Can I run multiple explicit jobs in parallel on one machine?
Yes. Create separate jobs in the Job Manager and set the number of processors per job under the Parallelization tab before submitting.

### Where does Abaqus Explicit store the ODB output file?
By default the ODB is written to the current working directory set in File > Set Work Directory, unless you override it in the job editor.

### Why does my explicit job stop with a time increment error?
The stable time increment dropped below the minimum, usually from distorted elements. Check the message file and refine the mesh or adjust mass scaling.

## Notes

Abaqus, Explicit, and Dassault Systemes are trademarks of Dassault Systemes or its subsidiaries. This page is an independent quick-start reference and is not affiliated with or endorsed by Dassault Systemes.

<!-- m:db751a862e -->

