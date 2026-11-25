=== FUN_140075c70 140075c70

ulonglong * FUN_140075c70(ulonglong *param_1,longlong *param_2,longlong *param_3)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  longlong lVar4;
  int iVar5;
  longlong *plVar6;
  longlong *plVar7;
  longlong lVar8;
  longlong *plVar9;
  longlong *plVar10;
  longlong *plVar11;
  longlong *plVar12;
  longlong *plVar13;
  bool bVar14;
  
  plVar12 = param_2 + ((longlong)param_3 - (longlong)param_2 >> 5) * 2;
  lVar8 = (longlong)param_3 + (-0x10 - (longlong)param_2) >> 4;
  if (lVar8 < 0x29) {
    plVar7 = param_3 + -2;
    plVar6 = param_2;
  }
  else {
    lVar8 = lVar8 + 1 >> 3;
    FUN_140078180(param_2,param_2 + lVar8 * 2,param_2 + lVar8 * 4);
    FUN_140078180(plVar12 + lVar8 * -2,plVar12,plVar12 + lVar8 * 2);
    plVar7 = param_3 + lVar8 * -2 + -2;
    FUN_140078180(param_3 + lVar8 * -4 + -2,plVar7,param_3 + -2);
    plVar6 = param_2 + lVar8 * 2;
  }
  FUN_140078180(plVar6,plVar12,plVar7);
  plVar6 = plVar12 + 2;
  if (param_2 < plVar12) {
    lVar8 = *plVar12;
    while( true ) {
      iVar2 = *(int *)(lVar8 + 0x4c);
      lVar4 = plVar12[-2];
      plVar7 = plVar12 + -2;
      iVar3 = *(int *)(lVar4 + 0x4c);
      bVar14 = SBORROW4(iVar3,iVar2);
      iVar5 = iVar3 - iVar2;
      if (iVar3 == iVar2) {
        iVar5 = *(int *)(lVar8 + 0x94);
        bVar14 = SBORROW4(iVar5,*(int *)(lVar4 + 0x94));
        iVar5 = iVar5 - *(int *)(lVar4 + 0x94);
      }
      if (bVar14 != iVar5 < 0) break;
      bVar14 = SBORROW4(iVar2,iVar3);
      iVar5 = iVar2 - iVar3;
      if (iVar2 == iVar3) {
        iVar5 = *(int *)(lVar8 + 0x94);
        bVar14 = SBORROW4(*(int *)(lVar4 + 0x94),iVar5);
        iVar5 = *(int *)(lVar4 + 0x94) - iVar5;
      }
      if ((bVar14 != iVar5 < 0) || (lVar8 = lVar4, plVar12 = plVar7, plVar7 <= param_2)) break;
    }
  }
  plVar7 = plVar6;
  plVar10 = plVar12;
  if (plVar6 < param_3) {
    lVar8 = *plVar12;
    iVar2 = *(int *)(lVar8 + 0x4c);
    while( true ) {
      iVar3 = *(int *)(*plVar6 + 0x4c);
      piVar1 = (int *)(*plVar6 + 0x94);
      bVar14 = SBORROW4(iVar3,iVar2);
      iVar5 = iVar3 - iVar2;
      if (iVar3 == iVar2) {
        iVar5 = *piVar1;
        bVar14 = SBORROW4(*(int *)(lVar8 + 0x94),iVar5);
        iVar5 = *(int *)(lVar8 + 0x94) - iVar5;
      }
      plVar7 = plVar6;
      if (bVar14 != iVar5 < 0) break;
      bVar14 = SBORROW4(iVar2,iVar3);
      iVar5 = iVar2 - iVar3;
      if (iVar2 == iVar3) {
        iVar5 = *piVar1;
        bVar14 = SBORROW4(iVar5,*(int *)(lVar8 + 0x94));
        iVar5 = iVar5 - *(int *)(lVar8 + 0x94);
      }
      if ((bVar14 != iVar5 < 0) || (plVar6 = plVar6 + 2, plVar7 = plVar6, param_3 <= plVar6)) break;
    }
  }
joined_r0x000140075dd9:
  do {
    plVar11 = plVar10;
    if (param_3 <= plVar6) {
joined_r0x000140075e4a:
      for (; param_2 < plVar10; plVar10 = plVar10 + -2) {
        plVar9 = plVar11 + -2;
        lVar8 = *plVar9;
        iVar2 = *(int *)(*plVar12 + 0x4c);
        piVar1 = (int *)(*plVar12 + 0x94);
        iVar3 = *(int *)(lVar8 + 0x4c);
        bVar14 = SBORROW4(iVar3,iVar2);
        iVar5 = iVar3 - iVar2;
        if (iVar3 == iVar2) {
          iVar5 = *piVar1;
          bVar14 = SBORROW4(iVar5,*(int *)(lVar8 + 0x94));
          iVar5 = iVar5 - *(int *)(lVar8 + 0x94);
        }
        plVar13 = plVar12;
        if (bVar14 == iVar5 < 0) {
          bVar14 = SBORROW4(iVar2,iVar3);
          iVar5 = iVar2 - iVar3;
          if (iVar2 == iVar3) {
            iVar5 = *piVar1;
            bVar14 = SBORROW4(*(int *)(lVar8 + 0x94),iVar5);
            iVar5 = *(int *)(lVar8 + 0x94) - iVar5;
          }
          if (bVar14 != iVar5 < 0) break;
          plVar13 = plVar12 + -2;
          if (plVar13 != plVar9) {
            lVar4 = *plVar13;
            *plVar13 = lVar8;
            *plVar9 = lVar4;
            lVar8 = plVar12[-1];
            plVar12[-1] = plVar11[-1];
            plVar11[-1] = lVar8;
          }
        }
        plVar11 = plVar9;
        plVar12 = plVar13;
      }
      if (plVar10 == param_2) {
        if (plVar6 == param_3) {
          *param_1 = (ulonglong)plVar12;
          param_1[1] = (ulonglong)plVar7;
          return param_1;
        }
        if (plVar7 != plVar6) {
          lVar8 = *plVar12;
          *plVar12 = *plVar7;
          *plVar7 = lVar8;
          lVar8 = plVar12[1];
          plVar12[1] = plVar7[1];
          plVar7[1] = lVar8;
        }
        lVar8 = *plVar12;
        *plVar12 = *plVar6;
        *plVar6 = lVar8;
        lVar8 = plVar12[1];
        plVar12[1] = plVar6[1];
        plVar6[1] = lVar8;
        plVar6 = plVar6 + 2;
        plVar7 = plVar7 + 2;
        plVar12 = plVar12 + 2;
      }
      else {
        plVar11 = plVar10 + -2;
        if (plVar6 == param_3) {
          plVar9 = plVar12 + -2;
          if (plVar11 != plVar9) {
            lVar8 = *plVar11;
            *plVar11 = *plVar9;
            *plVar9 = lVar8;
            lVar8 = plVar10[-1];
            plVar10[-1] = plVar12[-1];
            plVar12[-1] = lVar8;
          }
          lVar8 = *plVar9;
          *plVar9 = plVar7[-2];
          plVar7[-2] = lVar8;
          lVar8 = plVar12[-1];
          plVar12[-1] = plVar7[-1];
          plVar7[-1] = lVar8;
          plVar7 = plVar7 + -2;
          plVar12 = plVar9;
          plVar10 = plVar11;
        }
        else {
          lVar8 = *plVar6;
          *plVar6 = *plVar11;
          *plVar11 = lVar8;
          lVar8 = plVar6[1];
          plVar6[1] = plVar10[-1];
          plVar6 = plVar6 + 2;
          plVar10[-1] = lVar8;
          plVar10 = plVar11;
        }
      }
      goto joined_r0x000140075dd9;
    }
    lVar8 = *plVar6;
    iVar2 = *(int *)(*plVar12 + 0x4c);
    piVar1 = (int *)(*plVar12 + 0x94);
    iVar3 = *(int *)(lVar8 + 0x4c);
    bVar14 = SBORROW4(iVar2,iVar3);
    iVar5 = iVar2 - iVar3;
    if (iVar2 == iVar3) {
      iVar5 = *piVar1;
      bVar14 = SBORROW4(*(int *)(lVar8 + 0x94),iVar5);
      iVar5 = *(int *)(lVar8 + 0x94) - iVar5;
    }
    if (bVar14 == iVar5 < 0) {
      bVar14 = SBORROW4(iVar3,iVar2);
      iVar5 = iVar3 - iVar2;
      if (iVar3 == iVar2) {
        iVar5 = *piVar1;
        bVar14 = SBORROW4(iVar5,*(int *)(lVar8 + 0x94));
        iVar5 = iVar5 - *(int *)(lVar8 + 0x94);
      }
      if (bVar14 != iVar5 < 0) goto joined_r0x000140075e4a;
      if (plVar7 != plVar6) {
        lVar4 = *plVar7;
        *plVar7 = lVar8;
        *plVar6 = lVar4;
        lVar8 = plVar7[1];
        plVar7[1] = plVar6[1];
        plVar6[1] = lVar8;
      }
      plVar7 = plVar7 + 2;
    }
    plVar6 = plVar6 + 2;
  } while( true );
}


=== FUN_140076280 140076280

void FUN_140076280(longlong param_1,longlong param_2,ulonglong param_3,longlong *param_4)

{
  longlong lVar1;
  longlong *plVar2;
  int *piVar3;
  int iVar4;
  int iVar5;
  longlong lVar6;
  undefined8 uVar7;
  undefined8 uVar8;
  int iVar9;
  longlong lVar10;
  longlong *plVar11;
  undefined8 *puVar12;
  longlong lVar13;
  bool bVar14;
  
  lVar1 = param_3 - 1;
  lVar10 = param_2;
  while (lVar10 < lVar1 >> 1) {
    lVar13 = *(longlong *)(param_1 + 0x10 + lVar10 * 0x20);
    lVar6 = *(longlong *)(param_1 + 0x20 + lVar10 * 0x20);
    iVar5 = *(int *)(lVar6 + 0x4c);
    iVar4 = *(int *)(lVar13 + 0x4c);
    bVar14 = SBORROW4(iVar5,iVar4);
    iVar9 = iVar5 - iVar4;
    if (iVar5 == iVar4) {
      iVar4 = *(int *)(lVar6 + 0x94);
      iVar9 = *(int *)(lVar13 + 0x94);
      bVar14 = SBORROW4(iVar9,iVar4);
      iVar9 = iVar9 - iVar4;
    }
    lVar13 = lVar10 * 2 + (ulonglong)(bVar14 == iVar9 < 0) + 1;
    puVar12 = (undefined8 *)(lVar13 * 0x10 + param_1);
    uVar7 = *puVar12;
    uVar8 = puVar12[1];
    *puVar12 = 0;
    puVar12[1] = 0;
    *(undefined8 *)(param_1 + lVar10 * 0x10) = uVar7;
    plVar11 = *(longlong **)(param_1 + 8 + lVar10 * 0x10);
    *(undefined8 *)(param_1 + 8 + lVar10 * 0x10) = uVar8;
    lVar10 = lVar13;
    if (plVar11 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar11 + 1;
      lVar13 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar13 == 1) {
        (**(code **)*plVar11)(plVar11);
        LOCK();
        piVar3 = (int *)((longlong)plVar11 + 0xc);
        iVar4 = *piVar3;
        *piVar3 = *piVar3 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plVar11 + 8))(plVar11);
        }
      }
    }
  }
  if ((lVar10 == lVar1 >> 1) && ((param_3 & 1) == 0)) {
    uVar7 = *(undefined8 *)(param_1 + -0x10 + param_3 * 0x10);
    uVar8 = *(undefined8 *)(param_1 + -8 + param_3 * 0x10);
    *(undefined8 *)(param_1 + -0x10 + param_3 * 0x10) = 0;
    *(undefined8 *)(param_1 + -8 + param_3 * 0x10) = 0;
    *(undefined8 *)(param_1 + lVar10 * 0x10) = uVar7;
    plVar11 = *(longlong **)(param_1 + 8 + lVar10 * 0x10);
    *(undefined8 *)(param_1 + 8 + lVar10 * 0x10) = uVar8;
    lVar10 = lVar1;
    if (plVar11 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar11 + 1;
      lVar1 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar1 == 1) {
        (**(code **)*plVar11)(plVar11);
        LOCK();
        piVar3 = (int *)((longlong)plVar11 + 0xc);
        iVar4 = *piVar3;
        *piVar3 = *piVar3 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plVar11 + 8))(plVar11);
        }
      }
    }
  }
  while (param_2 < lVar10) {
    lVar13 = lVar10 + -1 >> 1;
    plVar11 = (longlong *)(lVar13 * 0x10 + param_1);
    lVar1 = *plVar11;
    iVar5 = *(int *)(lVar1 + 0x4c);
    iVar4 = *(int *)(*param_4 + 0x4c);
    bVar14 = SBORROW4(iVar5,iVar4);
    iVar9 = iVar5 - iVar4;
    if (iVar5 == iVar4) {
      iVar9 = *(int *)(*param_4 + 0x94);
      bVar14 = SBORROW4(iVar9,*(int *)(lVar1 + 0x94));
      iVar9 = iVar9 - *(int *)(lVar1 + 0x94);
    }
    if (bVar14 == iVar9 < 0) break;
    lVar6 = plVar11[1];
    *plVar11 = 0;
    plVar11[1] = 0;
    *(longlong *)(param_1 + lVar10 * 0x10) = lVar1;
    plVar11 = *(longlong **)(param_1 + 8 + lVar10 * 0x10);
    *(longlong *)(param_1 + 8 + lVar10 * 0x10) = lVar6;
    lVar10 = lVar13;
    if (plVar11 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar11 + 1;
      lVar1 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar1 == 1) {
        (**(code **)*plVar11)(plVar11);
        LOCK();
        piVar3 = (int *)((longlong)plVar11 + 0xc);
        iVar4 = *piVar3;
        *piVar3 = *piVar3 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plVar11 + 8))(plVar11);
        }
      }
    }
  }
  lVar1 = *param_4;
  lVar13 = param_4[1];
  *param_4 = 0;
  param_4[1] = 0;
  *(longlong *)(param_1 + lVar10 * 0x10) = lVar1;
  plVar11 = *(longlong **)(param_1 + 8 + lVar10 * 0x10);
  *(longlong *)(param_1 + 8 + lVar10 * 0x10) = lVar13;
  if (plVar11 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar11 + 1;
    lVar1 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar1 == 1) {
      (**(code **)*plVar11)(plVar11);
      LOCK();
      piVar3 = (int *)((longlong)plVar11 + 0xc);
      iVar4 = *piVar3;
      *piVar3 = *piVar3 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar11 + 8))(plVar11);
      }
    }
  }
  return;
}


=== FUN_14004e610 14004e610

ulonglong * FUN_14004e610(ulonglong *param_1,longlong *param_2,longlong *param_3)

{
  int iVar1;
  longlong lVar2;
  longlong *plVar3;
  longlong *plVar4;
  longlong *plVar5;
  longlong *plVar6;
  longlong *plVar7;
  longlong *plVar8;
  longlong *plVar9;
  
  plVar3 = param_2 + ((longlong)param_3 - (longlong)param_2 >> 5) * 2;
  FUN_14004f680(param_2,plVar3,param_3 + -2);
  plVar6 = plVar3 + 2;
  if (param_2 < plVar3) {
    lVar2 = *plVar3;
    do {
      plVar7 = plVar3 + -2;
      iVar1 = *(int *)(plVar3[-2] + 0x20);
      if ((iVar1 < *(int *)(lVar2 + 0x20)) || (*(int *)(lVar2 + 0x20) < iVar1)) break;
      lVar2 = plVar3[-2];
      plVar3 = plVar7;
    } while (param_2 < plVar7);
  }
  plVar7 = plVar6;
  plVar4 = plVar3;
  if (plVar6 < param_3) {
    do {
      plVar7 = plVar6;
      if ((*(int *)(*plVar6 + 0x20) < *(int *)(*plVar3 + 0x20)) ||
         (*(int *)(*plVar3 + 0x20) < *(int *)(*plVar6 + 0x20))) break;
      plVar6 = plVar6 + 2;
      plVar7 = plVar6;
    } while (plVar6 < param_3);
  }
joined_r0x00014004e6b3:
  do {
    plVar9 = plVar3;
    if (param_3 <= plVar6) {
joined_r0x00014004e6fe:
      for (; param_2 < plVar3; plVar3 = plVar3 + -2) {
        plVar8 = plVar9 + -2;
        iVar1 = *(int *)(*plVar8 + 0x20);
        plVar5 = plVar4;
        if (*(int *)(*plVar4 + 0x20) <= iVar1) {
          if (*(int *)(*plVar4 + 0x20) < iVar1) break;
          plVar5 = plVar4 + -2;
          if (plVar5 != plVar8) {
            lVar2 = *plVar5;
            *plVar5 = *plVar8;
            *plVar8 = lVar2;
            lVar2 = plVar4[-1];
            plVar4[-1] = plVar9[-1];
            plVar9[-1] = lVar2;
          }
        }
        plVar4 = plVar5;
        plVar9 = plVar8;
      }
      if (plVar3 == param_2) {
        if (plVar6 == param_3) {
          *param_1 = (ulonglong)plVar4;
          param_1[1] = (ulonglong)plVar7;
          return param_1;
        }
        if (plVar7 != plVar6) {
          lVar2 = *plVar4;
          *plVar4 = *plVar7;
          *plVar7 = lVar2;
          lVar2 = plVar4[1];
          plVar4[1] = plVar7[1];
          plVar7[1] = lVar2;
        }
        lVar2 = *plVar4;
        *plVar4 = *plVar6;
        *plVar6 = lVar2;
        lVar2 = plVar4[1];
        plVar4[1] = plVar6[1];
        plVar6[1] = lVar2;
        plVar6 = plVar6 + 2;
        plVar7 = plVar7 + 2;
        plVar4 = plVar4 + 2;
      }
      else {
        plVar9 = plVar3 + -2;
        if (plVar6 == param_3) {
          plVar5 = plVar4 + -2;
          if (plVar9 != plVar5) {
            lVar2 = *plVar9;
            *plVar9 = *plVar5;
            *plVar5 = lVar2;
            lVar2 = plVar3[-1];
            plVar3[-1] = plVar4[-1];
            plVar4[-1] = lVar2;
          }
          lVar2 = *plVar5;
          *plVar5 = plVar7[-2];
          plVar7[-2] = lVar2;
          lVar2 = plVar4[-1];
          plVar4[-1] = plVar7[-1];
          plVar7[-1] = lVar2;
          plVar7 = plVar7 + -2;
          plVar3 = plVar9;
          plVar4 = plVar5;
        }
        else {
          lVar2 = *plVar6;
          *plVar6 = *plVar9;
          *plVar9 = lVar2;
          lVar2 = plVar6[1];
          plVar6[1] = plVar3[-1];
          plVar6 = plVar6 + 2;
          plVar3[-1] = lVar2;
          plVar3 = plVar9;
        }
      }
      goto joined_r0x00014004e6b3;
    }
    iVar1 = *(int *)(*plVar6 + 0x20);
    if (iVar1 <= *(int *)(*plVar4 + 0x20)) {
      if (iVar1 < *(int *)(*plVar4 + 0x20)) goto joined_r0x00014004e6fe;
      if (plVar7 != plVar6) {
        lVar2 = *plVar7;
        *plVar7 = *plVar6;
        *plVar6 = lVar2;
        lVar2 = plVar7[1];
        plVar7[1] = plVar6[1];
        plVar6[1] = lVar2;
      }
      plVar7 = plVar7 + 2;
    }
    plVar6 = plVar6 + 2;
  } while( true );
}


=== FUN_14004f460 14004f460

void FUN_14004f460(longlong param_1,longlong param_2,ulonglong param_3,longlong *param_4)

{
  longlong lVar1;
  longlong *plVar2;
  int *piVar3;
  int iVar4;
  undefined8 uVar5;
  undefined8 uVar6;
  longlong lVar7;
  longlong lVar8;
  undefined8 *puVar9;
  longlong lVar10;
  longlong *plVar11;
  
  lVar1 = param_3 - 1;
  lVar8 = param_2;
  while (lVar8 < lVar1 >> 1) {
    lVar10 = (ulonglong)
             (*(int *)(*(longlong *)(param_1 + 0x10 + lVar8 * 0x20) + 0x20) <=
             *(int *)(*(longlong *)(param_1 + 0x20 + lVar8 * 0x20) + 0x20)) + 1 + lVar8 * 2;
    puVar9 = (undefined8 *)(lVar10 * 0x10 + param_1);
    uVar5 = *puVar9;
    uVar6 = puVar9[1];
    *puVar9 = 0;
    puVar9[1] = 0;
    *(undefined8 *)(param_1 + lVar8 * 0x10) = uVar5;
    plVar11 = *(longlong **)(param_1 + 8 + lVar8 * 0x10);
    *(undefined8 *)(param_1 + 8 + lVar8 * 0x10) = uVar6;
    lVar8 = lVar10;
    if (plVar11 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar11 + 1;
      lVar10 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar10 == 1) {
        (**(code **)*plVar11)(plVar11);
        LOCK();
        piVar3 = (int *)((longlong)plVar11 + 0xc);
        iVar4 = *piVar3;
        *piVar3 = *piVar3 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plVar11 + 8))(plVar11);
        }
      }
    }
  }
  if ((lVar8 == lVar1 >> 1) && ((param_3 & 1) == 0)) {
    uVar5 = *(undefined8 *)(param_1 + -0x10 + param_3 * 0x10);
    uVar6 = *(undefined8 *)(param_1 + -8 + param_3 * 0x10);
    *(undefined8 *)(param_1 + -0x10 + param_3 * 0x10) = 0;
    *(undefined8 *)(param_1 + -8 + param_3 * 0x10) = 0;
    *(undefined8 *)(param_1 + lVar8 * 0x10) = uVar5;
    plVar11 = *(longlong **)(param_1 + 8 + lVar8 * 0x10);
    *(undefined8 *)(param_1 + 8 + lVar8 * 0x10) = uVar6;
    lVar8 = lVar1;
    if (plVar11 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar11 + 1;
      lVar1 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar1 == 1) {
        (**(code **)*plVar11)(plVar11);
        LOCK();
        piVar3 = (int *)((longlong)plVar11 + 0xc);
        iVar4 = *piVar3;
        *piVar3 = *piVar3 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plVar11 + 8))(plVar11);
        }
      }
    }
  }
  while (param_2 < lVar8) {
    lVar10 = lVar8 + -1 >> 1;
    plVar11 = (longlong *)(lVar10 * 0x10 + param_1);
    lVar1 = *plVar11;
    if (*(int *)(*param_4 + 0x20) <= *(int *)(lVar1 + 0x20)) break;
    lVar7 = plVar11[1];
    *plVar11 = 0;
    plVar11[1] = 0;
    *(longlong *)(param_1 + lVar8 * 0x10) = lVar1;
    plVar11 = *(longlong **)(param_1 + 8 + lVar8 * 0x10);
    *(longlong *)(param_1 + 8 + lVar8 * 0x10) = lVar7;
    lVar8 = lVar10;
    if (plVar11 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar11 + 1;
      lVar1 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar1 == 1) {
        (**(code **)*plVar11)(plVar11);
        LOCK();
        piVar3 = (int *)((longlong)plVar11 + 0xc);
        iVar4 = *piVar3;
        *piVar3 = *piVar3 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plVar11 + 8))(plVar11);
        }
      }
    }
  }
  lVar1 = *param_4;
  lVar10 = param_4[1];
  *param_4 = 0;
  param_4[1] = 0;
  *(longlong *)(param_1 + lVar8 * 0x10) = lVar1;
  plVar11 = *(longlong **)(param_1 + 8 + lVar8 * 0x10);
  *(longlong *)(param_1 + 8 + lVar8 * 0x10) = lVar10;
  if (plVar11 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar11 + 1;
    lVar1 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar1 == 1) {
      (**(code **)*plVar11)(plVar11);
      LOCK();
      piVar3 = (int *)((longlong)plVar11 + 0xc);
      iVar4 = *piVar3;
      *piVar3 = *piVar3 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar11 + 8))(plVar11);
      }
    }
  }
  return;
}


=== FUN_14006f390 14006f390

undefined8 * FUN_14006f390(longlong *param_1,undefined8 *param_2,int *param_3,longlong *param_4)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  bool bVar5;
  longlong *plVar6;
  longlong *plVar7;
  undefined8 uVar8;
  longlong *local_68;
  undefined8 uStack_60;
  longlong *local_58;
  uint uStack_50;
  undefined4 uStack_4c;
  
  plVar3 = (longlong *)*param_1;
  local_58 = (longlong *)plVar3[1];
  uStack_50 = 0;
  plVar7 = plVar3;
  if (*(char *)((longlong)local_58 + 0x19) == '\0') {
    plVar6 = local_58;
    do {
      local_58 = plVar6;
      bVar5 = *param_3 <= (int)local_58[4];
      if (bVar5) {
        plVar6 = (longlong *)*local_58;
        plVar7 = local_58;
      }
      else {
        plVar6 = (longlong *)local_58[2];
      }
      uStack_50 = (uint)bVar5;
    } while (*(char *)((longlong)plVar6 + 0x19) == '\0');
  }
  if ((*(char *)((longlong)plVar7 + 0x19) == '\0') && ((int)plVar7[4] <= *param_3)) {
    if (param_4[1] != 0) {
      LOCK();
      piVar1 = (int *)(param_4[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    lVar4 = param_4[1];
    plVar7[5] = *param_4;
    plVar3 = (longlong *)plVar7[6];
    plVar7[6] = lVar4;
    if (plVar3 != (longlong *)0x0) {
      LOCK();
      plVar6 = plVar3 + 1;
      lVar4 = *plVar6;
      *(int *)plVar6 = (int)*plVar6 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar3)(plVar3);
        LOCK();
        piVar1 = (int *)((longlong)plVar3 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar3 + 8))(plVar3);
        }
      }
    }
    *param_2 = plVar7;
    *(undefined1 *)(param_2 + 1) = 0;
  }
  else {
    if (param_1[1] == 0x492492492492492) {
                    /* WARNING: Subroutine does not return */
      FUN_140008790();
    }
    uStack_60 = 0;
    local_68 = param_1;
    plVar7 = (longlong *)FUN_1400f3188(0x38);
    *(int *)(plVar7 + 4) = *param_3;
    plVar7[5] = 0;
    plVar7[6] = 0;
    if (param_4[1] != 0) {
      LOCK();
      piVar1 = (int *)(param_4[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar7[5] = *param_4;
    plVar7[6] = param_4[1];
    *plVar7 = (longlong)plVar3;
    plVar7[1] = (longlong)plVar3;
    plVar7[2] = (longlong)plVar3;
    *(undefined2 *)(plVar7 + 3) = 0;
    local_68 = local_58;
    uStack_60 = CONCAT44(uStack_4c,uStack_50);
    uVar8 = FUN_140007ce0(param_1,&local_68);
    *param_2 = uVar8;
    *(undefined1 *)(param_2 + 1) = 1;
  }
  return param_2;
}


=== FUN_14006ee50 14006ee50

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14006ee50(longlong *param_1,undefined8 *param_2,longlong param_3,undefined1 param_4)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 uVar4;
  undefined8 uVar5;
  longlong *plVar6;
  longlong lVar7;
  ulonglong uVar8;
  undefined8 *puVar9;
  longlong lVar10;
  longlong lVar11;
  undefined1 auStack_88 [32];
  undefined1 local_68;
  undefined8 *local_58;
  longlong *local_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  uVar8 = (longlong)param_2 - (longlong)param_1;
  while( true ) {
    if ((longlong)(uVar8 & 0xfffffffffffffff0) < 0x201) {
      FUN_14004da40(param_1,param_2);
      return;
    }
    if (param_3 < 1) break;
    FUN_14004e610(&local_58,param_1,param_2,param_4);
    plVar6 = local_50;
    puVar9 = local_58;
    param_3 = (param_3 >> 1) + (param_3 >> 2);
    if ((longlong)((longlong)local_58 - (longlong)param_1 & 0xfffffffffffffff0U) <
        (longlong)((longlong)param_2 - (longlong)local_50 & 0xfffffffffffffff0U)) {
      FUN_14006ee50(param_1,local_58,param_3,param_4);
      puVar9 = param_2;
      param_1 = plVar6;
    }
    else {
      FUN_14006ee50(local_50,param_2,param_3,param_4);
    }
    uVar8 = (longlong)puVar9 - (longlong)param_1;
    param_2 = puVar9;
  }
  lVar10 = (longlong)param_2 - (longlong)param_1 >> 4;
  lVar11 = (longlong)param_2 - (longlong)param_1 >> 5;
  if (0 < lVar11) {
    puVar9 = param_1 + lVar11 * 2 + -1;
    do {
      local_58 = (undefined8 *)puVar9[-1];
      lVar11 = lVar11 + -1;
      local_50 = (longlong *)*puVar9;
      puVar9[-1] = 0;
      *puVar9 = 0;
      local_68 = param_4;
      FUN_14004f460(param_1,lVar11,lVar10,&local_58);
      plVar6 = local_50;
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar1 = local_50 + 1;
        lVar7 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar7 == 1) {
          (**(code **)*local_50)(local_50);
          LOCK();
          piVar2 = (int *)((longlong)plVar6 + 0xc);
          iVar3 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar6 + 8))(plVar6);
          }
        }
      }
      puVar9 = puVar9 + -2;
    } while (0 < lVar11);
  }
  if (lVar10 < 2) {
    return;
  }
  do {
    puVar9 = param_2 + -2;
    local_58 = (undefined8 *)*puVar9;
    *puVar9 = 0;
    local_50 = (longlong *)param_2[-1];
    param_2[-1] = 0;
    uVar4 = param_1[1];
    param_1[1] = 0;
    uVar5 = *param_1;
    *param_1 = 0;
    plVar6 = (longlong *)param_2[-1];
    *puVar9 = uVar5;
    param_2[-1] = uVar4;
    if (plVar6 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar6 + 1;
      lVar11 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar11 == 1) {
        (**(code **)*plVar6)(plVar6);
        LOCK();
        piVar2 = (int *)((longlong)plVar6 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
    local_68 = param_4;
    FUN_14004f460(param_1,0,(longlong)puVar9 - (longlong)param_1 >> 4,&local_58);
    plVar6 = local_50;
    if (local_50 != (longlong *)0x0) {
      LOCK();
      plVar1 = local_50 + 1;
      lVar11 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar11 == 1) {
        (**(code **)*local_50)(local_50);
        LOCK();
        piVar2 = (int *)((longlong)plVar6 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
    param_2 = puVar9;
  } while (0x1f < (longlong)((longlong)puVar9 - (longlong)param_1 & 0xfffffffffffffff0U));
  return;
}


=== FUN_14006f0f0 14006f0f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14006f0f0(longlong *param_1,undefined8 *param_2,longlong param_3,undefined1 param_4)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 uVar4;
  undefined8 uVar5;
  longlong *plVar6;
  longlong lVar7;
  ulonglong uVar8;
  undefined8 *puVar9;
  longlong lVar10;
  longlong lVar11;
  undefined1 auStack_88 [32];
  undefined1 local_68;
  undefined8 *local_58;
  longlong *local_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  uVar8 = (longlong)param_2 - (longlong)param_1;
  while( true ) {
    if ((longlong)(uVar8 & 0xfffffffffffffff0) < 0x201) {
      FUN_140075a60(param_1,param_2);
      return;
    }
    if (param_3 < 1) break;
    FUN_140075c70(&local_58,param_1,param_2,param_4);
    plVar6 = local_50;
    puVar9 = local_58;
    param_3 = (param_3 >> 1) + (param_3 >> 2);
    if ((longlong)((longlong)local_58 - (longlong)param_1 & 0xfffffffffffffff0U) <
        (longlong)((longlong)param_2 - (longlong)local_50 & 0xfffffffffffffff0U)) {
      FUN_14006f0f0(param_1,local_58,param_3,param_4);
      puVar9 = param_2;
      param_1 = plVar6;
    }
    else {
      FUN_14006f0f0(local_50,param_2,param_3,param_4);
    }
    uVar8 = (longlong)puVar9 - (longlong)param_1;
    param_2 = puVar9;
  }
  lVar10 = (longlong)param_2 - (longlong)param_1 >> 4;
  lVar11 = (longlong)param_2 - (longlong)param_1 >> 5;
  if (0 < lVar11) {
    puVar9 = param_1 + lVar11 * 2 + -1;
    do {
      local_58 = (undefined8 *)puVar9[-1];
      lVar11 = lVar11 + -1;
      local_50 = (longlong *)*puVar9;
      puVar9[-1] = 0;
      *puVar9 = 0;
      local_68 = param_4;
      FUN_140076280(param_1,lVar11,lVar10,&local_58);
      plVar6 = local_50;
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar1 = local_50 + 1;
        lVar7 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar7 == 1) {
          (**(code **)*local_50)(local_50);
          LOCK();
          piVar2 = (int *)((longlong)plVar6 + 0xc);
          iVar3 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar6 + 8))(plVar6);
          }
        }
      }
      puVar9 = puVar9 + -2;
    } while (0 < lVar11);
  }
  if (lVar10 < 2) {
    return;
  }
  do {
    puVar9 = param_2 + -2;
    local_58 = (undefined8 *)*puVar9;
    *puVar9 = 0;
    local_50 = (longlong *)param_2[-1];
    param_2[-1] = 0;
    uVar4 = param_1[1];
    param_1[1] = 0;
    uVar5 = *param_1;
    *param_1 = 0;
    plVar6 = (longlong *)param_2[-1];
    *puVar9 = uVar5;
    param_2[-1] = uVar4;
    if (plVar6 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar6 + 1;
      lVar11 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar11 == 1) {
        (**(code **)*plVar6)(plVar6);
        LOCK();
        piVar2 = (int *)((longlong)plVar6 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
    local_68 = param_4;
    FUN_140076280(param_1,0,(longlong)puVar9 - (longlong)param_1 >> 4,&local_58);
    plVar6 = local_50;
    if (local_50 != (longlong *)0x0) {
      LOCK();
      plVar1 = local_50 + 1;
      lVar11 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar11 == 1) {
        (**(code **)*local_50)(local_50);
        LOCK();
        piVar2 = (int *)((longlong)plVar6 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
    param_2 = puVar9;
  } while (0x1f < (longlong)((longlong)puVar9 - (longlong)param_1 & 0xfffffffffffffff0U));
  return;
}


