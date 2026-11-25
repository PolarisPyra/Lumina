=== FUN_1400108e0 1400108e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

int * FUN_1400108e0(undefined8 param_1,int *param_2,longlong *param_3,int *param_4)

{
  longlong lVar1;
  float fVar2;
  double dVar3;
  int iVar4;
  int *piVar5;
  int iVar6;
  int iVar7;
  ulonglong uVar8;
  longlong lVar9;
  longlong *plVar10;
  longlong *plVar11;
  longlong *plVar12;
  longlong *plVar13;
  float fVar14;
  double dVar15;
  float fVar16;
  float fVar17;
  undefined1 auStack_f8 [32];
  int local_d8;
  int local_d4;
  longlong *local_d0;
  longlong *local_c8;
  longlong *local_c0;
  longlong *plStack_b8;
  longlong *local_b0;
  longlong local_a8;
  longlong *plStack_a0;
  ulonglong local_98;
  
  local_98 = DAT_1403f19c0 ^ (ulonglong)auStack_f8;
  param_2[0] = 0;
  param_2[1] = 0;
  param_2[2] = 0;
  param_2[3] = 0;
  if (*param_3 != 0) {
    iVar7 = *(int *)(*param_3 + 0x38);
    if (param_4 == (int *)0x0) {
      *param_2 = iVar7;
      param_2[2] = *(int *)(*param_3 + 0x3c) + *(int *)(*param_3 + 0x38);
      iVar7 = *(int *)(*param_3 + 0x4c);
      param_2[1] = iVar7;
    }
    else {
      if (*param_4 <= iVar7) {
        iVar7 = *param_4;
      }
      *param_2 = iVar7;
      iVar7 = *(int *)(*param_3 + 0x3c) + *(int *)(*param_3 + 0x38);
      if (iVar7 <= param_4[2]) {
        iVar7 = param_4[2];
      }
      param_2[2] = iVar7;
      iVar7 = *(int *)(*param_3 + 0x4c);
      if (param_4[1] <= *(int *)(*param_3 + 0x4c)) {
        iVar7 = param_4[1];
      }
      param_2[1] = iVar7;
      iVar7 = *(int *)(*param_3 + 0x4c);
      if (*(int *)(*param_3 + 0x4c) <= param_4[3]) {
        iVar7 = param_4[3];
      }
    }
    param_2[3] = iVar7;
    lVar9 = *param_3;
    if ((*(int *)(lVar9 + 0x24) == 10) && (*(int *)(lVar9 + 0x28) == 1)) {
      local_c0 = (longlong *)0x0;
      plStack_b8 = (longlong *)0x0;
      local_b0 = (longlong *)0x0;
      if (param_3[1] != 0) {
        LOCK();
        piVar5 = (int *)(param_3[1] + 8);
        *piVar5 = *piVar5 + 1;
        UNLOCK();
      }
      dVar3 = DAT_140398678;
      fVar2 = DAT_14039860c;
      lVar9 = *param_3;
      plVar12 = (longlong *)param_3[1];
      local_c8 = *(longlong **)(lVar9 + 0x60);
      plVar10 = *(longlong **)(lVar9 + 0x58);
      plVar11 = (longlong *)0x0;
      local_d0 = plVar12;
      local_a8 = lVar9;
      plStack_a0 = plVar12;
      if (plVar10 != local_c8) {
        do {
          if (*(int *)(*plVar10 + 0x28) == 2) {
            if (plVar11 == local_b0) {
              FUN_140020c00(&local_c0,plVar11,plVar10);
LAB_140010c74:
              plVar11 = plStack_b8;
            }
            else {
              *plVar11 = 0;
              plVar11[1] = 0;
              if (plVar10[1] != 0) {
                LOCK();
                piVar5 = (int *)(plVar10[1] + 8);
                *piVar5 = *piVar5 + 1;
                UNLOCK();
              }
              *plVar11 = *plVar10;
              plVar11[1] = plVar10[1];
              plStack_b8 = plStack_b8 + 2;
              plVar11 = plStack_b8;
            }
          }
          else {
            plVar13 = plVar12;
            if (local_c0 != plVar11) {
              iVar7 = *param_2;
              plVar12 = local_c0;
              local_d8 = param_2[2];
              local_d4 = param_2[3];
              do {
                lVar1 = *plVar10;
                dVar15 = (double)(((float)*(int *)(*plVar12 + 0x4c) - (float)*(int *)(lVar9 + 0x4c))
                                 / ((float)*(int *)(lVar1 + 0x4c) - (float)*(int *)(lVar9 + 0x4c)));
                fVar17 = (float)((double)((float)*(int *)(lVar1 + 0x38) +
                                         (float)*(int *)(lVar1 + 0x3c) * fVar2) * dVar15 +
                                (double)((float)*(int *)(lVar9 + 0x3c) * fVar2 +
                                        (float)*(int *)(lVar9 + 0x38)) * (dVar3 - dVar15));
                fVar16 = (float)((double)*(int *)(lVar9 + 0x3c) * (dVar3 - dVar15) +
                                (double)*(int *)(lVar1 + 0x3c) * dVar15) * fVar2;
                fVar14 = floorf(fVar17 - fVar16);
                iVar4 = (int)fVar14;
                if (iVar7 <= (int)fVar14) {
                  iVar4 = iVar7;
                }
                iVar7 = iVar4;
                *param_2 = iVar7;
                fVar14 = ceilf(fVar17 + fVar16);
                iVar4 = (int)fVar14;
                if ((int)fVar14 <= local_d8) {
                  iVar4 = local_d8;
                }
                param_2[2] = iVar4;
                iVar6 = *(int *)(*plVar12 + 0x4c);
                if (*(int *)(*plVar12 + 0x4c) <= local_d4) {
                  iVar6 = local_d4;
                }
                param_2[3] = iVar6;
                plVar12 = plVar12 + 2;
                local_d8 = iVar4;
                local_d4 = iVar6;
              } while (plVar12 != plVar11);
              plVar13 = local_d0;
            }
            if (local_c0 != plVar11) {
              FUN_140020260(local_c0,plVar11);
              plStack_b8 = local_c0;
              plVar11 = local_c0;
            }
            iVar7 = *(int *)(*plVar10 + 0x38);
            if (*param_2 <= *(int *)(*plVar10 + 0x38)) {
              iVar7 = *param_2;
            }
            *param_2 = iVar7;
            iVar7 = *(int *)(*plVar10 + 0x3c) + *(int *)(*plVar10 + 0x38);
            if (iVar7 <= param_2[2]) {
              iVar7 = param_2[2];
            }
            param_2[2] = iVar7;
            iVar7 = *(int *)(*plVar10 + 0x4c);
            if (*(int *)(*plVar10 + 0x4c) <= param_2[3]) {
              iVar7 = param_2[3];
            }
            param_2[3] = iVar7;
            if (plVar10[1] != 0) {
              LOCK();
              piVar5 = (int *)(plVar10[1] + 8);
              *piVar5 = *piVar5 + 1;
              UNLOCK();
              plVar11 = plStack_b8;
            }
            lVar9 = *plVar10;
            plVar12 = (longlong *)plVar10[1];
            local_d0 = plVar12;
            local_a8 = lVar9;
            plStack_a0 = plVar12;
            if (plVar13 != (longlong *)0x0) {
              LOCK();
              plVar11 = plVar13 + 1;
              lVar1 = *plVar11;
              *(int *)plVar11 = (int)*plVar11 + -1;
              UNLOCK();
              if ((int)lVar1 == 1) {
                (**(code **)*plVar13)(plVar13);
                LOCK();
                piVar5 = (int *)((longlong)plVar13 + 0xc);
                iVar7 = *piVar5;
                *piVar5 = *piVar5 + -1;
                UNLOCK();
                if (iVar7 == 1) {
                  (**(code **)(*plVar13 + 8))(plVar13);
                }
              }
              goto LAB_140010c74;
            }
          }
          plVar10 = plVar10 + 2;
        } while (plVar10 != local_c8);
      }
      if (plVar12 != (longlong *)0x0) {
        LOCK();
        plVar10 = plVar12 + 1;
        lVar9 = *plVar10;
        *(int *)plVar10 = (int)*plVar10 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plVar12)(plVar12);
          LOCK();
          piVar5 = (int *)((longlong)plVar12 + 0xc);
          iVar7 = *piVar5;
          *piVar5 = *piVar5 + -1;
          UNLOCK();
          if (iVar7 == 1) {
            (**(code **)(*plVar12 + 8))(plVar12);
          }
        }
        plVar11 = plStack_b8;
      }
      if (local_c0 != (longlong *)0x0) {
        FUN_140020260(local_c0,plVar11);
        uVar8 = (longlong)local_b0 - (longlong)local_c0 & 0xfffffffffffffff0;
        if (0xfff < uVar8) {
          if (0x1f < (ulonglong)((longlong)local_c0 + (-8 - local_c0[-1]))) {
                    /* WARNING: Subroutine does not return */
            FUN_1402a2d34(local_c0[-1],uVar8 + 0x27);
          }
        }
        FUN_140004c40();
      }
    }
    else {
      lVar1 = *(longlong *)(lVar9 + 0x60);
      for (lVar9 = *(longlong *)(lVar9 + 0x58); lVar9 != lVar1; lVar9 = lVar9 + 0x10) {
        piVar5 = (int *)FUN_1400108e0(param_1,&local_a8,lVar9,param_2);
        iVar7 = piVar5[1];
        iVar4 = piVar5[2];
        iVar6 = piVar5[3];
        *param_2 = *piVar5;
        param_2[1] = iVar7;
        param_2[2] = iVar4;
        param_2[3] = iVar6;
      }
    }
  }
  return param_2;
}


=== FUN_14000f420 14000f420

void FUN_14000f420(int *param_1,undefined8 *param_2)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  longlong *plVar5;
  char cVar6;
  longlong *plVar7;
  
  plVar3 = (longlong *)param_2[1];
  plVar7 = (longlong *)*param_2;
  do {
    if (plVar7 == plVar3) {
      return;
    }
    cVar6 = FUN_14000e560(plVar7,*(undefined8 *)(param_1 + 6));
    if (cVar6 != '\0') {
      lVar4 = *plVar7;
      iVar2 = *(int *)(lVar4 + 0x4c);
      if (param_1[2] <= iVar2) {
        if (*(int *)(lVar4 + 0x24) == 0xb) {
          if (((iVar2 <= param_1[3]) && (*param_1 < 1)) && (0xf < param_1[1])) {
            iVar2 = param_1[8];
joined_r0x00014000f4aa:
            if ((iVar2 == 0) || (iVar2 == *(int *)(lVar4 + 0x24))) {
              lVar4 = *(longlong *)(param_1 + 4);
              plVar5 = *(longlong **)(lVar4 + 8);
              if (plVar5 == *(longlong **)(lVar4 + 0x10)) {
                FUN_1400209b0(lVar4,plVar5,plVar7);
              }
              else {
                *plVar5 = 0;
                plVar5[1] = 0;
                if (plVar7[1] != 0) {
                  LOCK();
                  piVar1 = (int *)(plVar7[1] + 8);
                  *piVar1 = *piVar1 + 1;
                  UNLOCK();
                }
                *plVar5 = *plVar7;
                plVar5[1] = plVar7[1];
                *(longlong *)(lVar4 + 8) = *(longlong *)(lVar4 + 8) + 0x10;
              }
            }
          }
        }
        else if (((iVar2 <= param_1[3]) && (*param_1 <= *(int *)(lVar4 + 0x38))) &&
                (*(int *)(lVar4 + 0x38) + *(int *)(lVar4 + 0x3c) <= param_1[1])) {
          iVar2 = param_1[8];
          goto joined_r0x00014000f4aa;
        }
      }
      FUN_14000f420(param_1,*plVar7 + 0x58);
    }
    plVar7 = plVar7 + 2;
  } while( true );
}


=== FUN_14000f520 14000f520

void FUN_14000f520(undefined8 *param_1,longlong param_2)

{
  int *piVar1;
  undefined8 *puVar2;
  
  puVar2 = *(undefined8 **)(param_2 + 8);
  if (puVar2 == *(undefined8 **)(param_2 + 0x10)) {
    FUN_1400209b0(param_2,puVar2,param_1);
    return;
  }
  *puVar2 = 0;
  puVar2[1] = 0;
  if (param_1[1] != 0) {
    LOCK();
    piVar1 = (int *)(param_1[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  *puVar2 = *param_1;
  puVar2[1] = param_1[1];
  *(longlong *)(param_2 + 8) = *(longlong *)(param_2 + 8) + 0x10;
  return;
}


=== FUN_1400176e0 1400176e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400176e0(longlong param_1,int *param_2)

{
  float fVar1;
  float fVar2;
  undefined8 uVar3;
  undefined8 uVar4;
  double dVar5;
  double dVar6;
  double dVar7;
  float fVar8;
  undefined1 auStack_98 [32];
  undefined8 local_78;
  undefined1 local_68 [16];
  float local_58;
  float local_54;
  float local_50;
  float local_4c;
  ulonglong local_48;
  
  dVar5 = DAT_140398678;
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  if (*(char *)(*(longlong *)(param_1 + 8) + 0xd8) != '\0') {
    dVar6 = (double)(*(int *)(*(longlong *)(param_1 + 8) + 0xe0) - param_2[0xc]) /
            (double)param_2[0xe];
    dVar6 = (double)FUN_1402a8ee4((DAT_140398678 - dVar6) * (double)param_2[3] +
                                  (double)param_2[1] * dVar6);
    dVar7 = (double)(*(int *)(*(longlong *)(param_1 + 8) + 0xe8) - param_2[0xc]) /
            (double)param_2[0xe];
    dVar7 = (double)FUN_1402a8ee4((dVar5 - dVar7) * (double)param_2[3] + (double)param_2[1] * dVar7)
    ;
    fVar8 = *(float *)(*(longlong *)(param_1 + 8) + 0xdc);
    fVar1 = *(float *)(*(longlong *)(param_1 + 8) + 0xe4);
    fVar2 = fVar1;
    if (fVar8 < fVar1) {
      fVar2 = fVar8;
    }
    if (fVar8 <= fVar1) {
      fVar8 = fVar1;
    }
    uVar3 = *(undefined8 *)(param_1 + 0x110);
    local_58 = (float)(int)((dVar5 - (double)(fVar2 * DAT_1403985ec)) * (double)*param_2 +
                           (double)param_2[2] * (double)(fVar2 * DAT_1403985ec));
    local_54 = (float)(int)dVar7;
    uVar4 = *(undefined8 *)(param_1 + 0x28);
    local_4c = (float)(int)dVar6;
    local_50 = (float)(int)((dVar5 - (double)(fVar8 * DAT_1403985ec)) * (double)*param_2 +
                           (double)param_2[2] * (double)(fVar8 * DAT_1403985ec));
    FUN_140105030(local_68,&local_58);
    FUN_14010696c(uVar4,local_68,uVar3);
    uVar3 = *(undefined8 *)(param_1 + 0x28);
    uVar4 = *(undefined8 *)(param_1 + 0x108);
    FUN_140105030(local_68,&local_58);
    local_78 = 0;
    FUN_14010678c(uVar3,local_68,uVar4,DAT_140398620);
  }
  return;
}


